//! What is known about making and how it passes between people: books read, bought,
//! lent and copied, lessons, and the errands that pay in a book, a key or an ingredient.

use crate::receipt::Receipt;
use a2_base::ids::*;
use a2_base::Permille;
use a2_content::runtime::{RelRuleName};
use a2_content::{Content, ItemKind};
use a2_protocol::{Bundle, Failure, Good, Proposal, Window};
use crate::state::*;
use crate::World;

impl World {
    /// Whether someone could follow a book: its craft slotted and practised enough. A
    /// book of facts asks nothing of its reader.
    pub fn can_follow(&self,id:PlayerId,book:ItemKindId)->bool {
        let Some(book)=self.content.book(book) else {return false;};
        let player=&self.players[id.index()];
        book.craft.is_none_or(|craft|player.slots.contains(&Some(craft))&&player.proficiency.get(&craft).is_some_and(|held|held.get()>=book.min_proficiency))
    }
    /// Whether someone could follow a recipe if it were shown to them: as its book, or
    /// with its craft slotted where no book holds it.
    pub fn can_learn(&self,id:PlayerId,recipe:RecipeId)->bool {
        match self.content.book_of(recipe) {Some(book)=>self.can_follow(id,book.item),None=>self.players[id.index()].slots.contains(&Some(self.content.recipes[recipe.index()].craft))}
    }
    /// Reads a book the reader holds. Whoever can follow it learns every recipe in it
    /// and where the keys those recipes ask for come from.
    pub(crate) fn read_book(&mut self,id:PlayerId,item:ItemId)->Result<(),Failure> {
        let kind=self.items[item.index()].kind;
        if !self.can_follow(id,kind) {return Err(Failure::MissingSkill);}
        let teaches=self.content.book(kind).expect("a book that can be followed is in the book table").teaches.clone();
        let mut learned=0i32;
        for &recipe in &teaches {if self.learn_recipe(id,recipe) {learned+=1;}}
        let confidence=Permille::new(i32::from(self.content.tuning.confidence_tell)+i32::from(self.guild_work_effect(id,a2_protocol::GuildWork::Library).max(0)));
        let keys:Vec<ItemKindId>=teaches.iter().flat_map(|recipe|self.content.recipes[recipe.index()].keys.iter().map(|(key,_)|*key)).collect();
        for key in keys {self.learn_key_source(id,key,Source::Book(item),confidence);}
        if learned>0 {self.record(Receipt::BookRead {reader:id,book:item,lessons_learned:learned},self.players[id.index()].body.location);}
        Ok(())
    }
    /// Whether more of a book may be written out by hand: only one of which any number
    /// exist. A book the world holds a counted few of stays that few.
    pub fn may_copy(&self,kind:ItemKindId)->bool {self.content.book(kind).is_none_or(|book|book.copies.is_none())}
    /// A book that lies about a place, for whoever comes on it first: as many are found
    /// there in a world as the book has copies. Says which was found, if one was.
    pub(crate) fn find_book(&mut self,id:PlayerId,location:LocationId)->Option<ItemId> {
        let content=self.content.clone();
        let book=content.books.iter().find(|book|book.from==a2_content::Origin::Find(location)&&self.items.iter().filter(|item|item.kind==book.item).count()<usize::from(book.copies.unwrap_or(1)))?;
        if self.players[id.index()].unique_items.len()>=16 {return None;}
        let item=self.create_item(book.item,id, crate::ledger::Source::Found);
        self.record(Receipt::BookFound {finder:id,book:item,recovered:0},location);
        Some(item)
    }
    /// What a shop charges for a book it sells that is not on its shelves with its other stock.
    pub(crate) fn shop_book_price(&self,vendor:VendorId,item:ItemKindId)->Option<u32> {
        self.content.books_sold(vendor).find(|(book,_)|book.item==item).map(|(_,price)|price)
    }
    pub(crate) fn note_book_bought(&mut self,id:PlayerId,item:ItemId) {
        if self.content.items[self.items[item.index()].kind.index()].kind==ItemKind::Book {self.record(Receipt::BookBought {buyer:id,book:item},self.players[id.index()].body.location);}
    }
    /// A book that passed from one person to another for col.
    pub(crate) fn note_books_sold(&mut self,seller:PlayerId,buyer:PlayerId,give:&Bundle,commitment:CommitmentId,payment:i32) {
        let location=self.players[seller.index()].body.location;
        for good in &give.goods {
            if let Good::Item {item}=good&&self.content.items[self.items[item.index()].kind.index()].kind==ItemKind::Book {self.record_with_evidence(Receipt::BookSold {seller,buyer,book:*item,sale:commitment,price:payment},location,vec![crate::receipt::promise_reason(commitment)],None);}
        }
    }

    // ── Lessons ─────────────────────────────────────────────────────────────

    fn lesson_possible(&self,teacher:PlayerId,pupil:PlayerId,recipe:RecipeId)->Result<(),Failure> {
        if recipe.index()>=self.content.recipes.len() {return Err(Failure::InvalidParams);}
        if !self.can_teach(teacher,pupil,recipe)||self.knows_recipe(pupil,recipe) {return Err(Failure::InvalidParams);}
        if !self.can_learn(pupil,recipe)&&!self.may_hand_down(teacher,pupil,recipe) {return Err(Failure::MissingSkill);}
        if self.may_hand_down(teacher,pupil,recipe)&&self.players[pupil.index()].making.handed.len()>=super::MAX_HANDED_DOWN {return Err(Failure::NoRoom);}
        Ok(())
    }
    /// A lesson is the time it takes: both are to be at the place from the start of
    /// the window, and the recipe is the pupil's once they have been there together
    /// for as long as a lesson lasts.
    pub(crate) fn lesson_proposal(&mut self,teacher:PlayerId,pupil:PlayerId,recipe:RecipeId,fee:u32,at:LocationId,window:&Window)->Result<(),Failure> {
        // What the pupil knows and could follow is theirs to weigh: it is not the teacher's to know before asking.
        if recipe.index()>=self.content.recipes.len()||!self.can_teach(teacher,pupil,recipe) {return Err(Failure::InvalidParams);}
        if fee>i32::MAX as u32||window.end.0.saturating_sub(window.start.0)<self.guild_lesson_minutes(pupil) {return Err(Failure::InvalidParams);}
        let duty=|who,duty|Obligation {who,duty,status:OStatus::Pending};
        let obligations=vec![duty(teacher,Duty::BePresent),duty(pupil,Duty::BePresent),duty(pupil,Duty::Pay(fee))];
        self.commit_proposal(teacher,pupil,Proposal::Lesson {recipe,fee,at,window:window.clone()},(window.clone(),Some(at),obligations),None)
    }
    pub(crate) fn settle_lesson(&mut self,id:CommitmentId) {
        let commitment=self.standing.commitments.get(id.index()).expect("commitment ID is valid").clone();
        let Proposal::Lesson {recipe,fee,..}=commitment.proposal else {unreachable!("only a lesson is settled as one");};
        let (teacher,pupil)=(commitment.created_by,commitment.recipient);
        if self.time<commitment.window.start.plus_minutes(self.guild_lesson_minutes(pupil)) {return;}
        // Both came. What is left is the pupil's to pay, unless there is no longer anything to teach.
        self.terminal_obligation(id,0,OStatus::Met);self.terminal_obligation(id,1,OStatus::Met);
        if self.lesson_possible(teacher,pupil,recipe).is_err() {self.terminal_obligation(id,2,OStatus::Void);return;}
        if self.players[pupil.index()].wallet<fee {return;}
        self.ledger.service(crate::ledger::Service::Teaching,u64::from(fee));self.players[pupil.index()].wallet-=fee;
        self.players[teacher.index()].wallet=self.players[teacher.index()].wallet.checked_add(fee).expect("wallet overflow");self.note_group_earnings(teacher,fee);
        self.learn_recipe(pupil,recipe);
        let keys:Vec<ItemKindId>=self.content.recipes[recipe.index()].keys.iter().map(|(key,_)|*key).collect();
        let confidence=Permille::new(i32::from(self.content.tuning.confidence_tell));
        for key in keys {self.learn_key_source(pupil,key,Source::Told(teacher),confidence);}
        self.terminal_obligation(id,2,OStatus::Met);
        let event=self.record(Receipt::LessonGiven {teacher,pupil,lesson:id,recipe},self.players[teacher.index()].body.location);
        self.relation_effect(pupil,teacher,RelRuleName::TaughtMe,event,Some(id));
        if self.may_hand_down(teacher,pupil,recipe) {self.hand_down(teacher,pupil,recipe,event);}
    }

    // ── Loans ───────────────────────────────────────────────────────────────

    pub(crate) fn propose_loan(&mut self,lender:PlayerId,borrower:PlayerId,item:ItemId,at:LocationId,window:&Window)->Result<(),Failure> {
        let lent=self.items.get(item.index()).ok_or(Failure::MissingItems)?;
        if lent.owner!=ItemOwner::Player(lender) {return Err(Failure::MissingItems);}
        if !matches!(self.content.items[lent.kind.index()].kind,ItemKind::Book|ItemKind::Guide) {return Err(Failure::InvalidParams);}
        if self.players[borrower.index()].unique_items.len()>=16 {return Err(Failure::InvalidParams);}
        let duty=|who,duty|Obligation {who,duty,status:OStatus::Pending};
        let obligations=vec![duty(lender,Duty::Give(Bundle {goods:vec![Good::Item {item}]})),duty(borrower,Duty::ReturnItem(item))];
        self.commit_proposal(lender,borrower,Proposal::Loan {item,at,window:window.clone()},(window.clone(),Some(at),obligations),None)
    }
    /// Whether a borrower has had what a loan was for: everything the book teaches, if
    /// they could follow it at all. Anything else is held until the loan runs out.
    fn loan_read(&self,borrower:PlayerId,item:ItemId)->bool {
        let kind=self.items[item.index()].kind;
        self.content.book(kind).is_some_and(|book|!book.teaches.is_empty()&&self.can_follow(borrower,kind)&&book.teaches.iter().all(|recipe|self.knows_recipe(borrower,*recipe)))
    }
    /// The two halves of a loan, each when both are at the place: the thing is handed
    /// over, and it is handed back once it has been read or the loan has run out.
    pub(crate) fn settle_loan(&mut self,id:CommitmentId) {
        let commitment=self.standing.commitments.get(id.index()).expect("commitment ID is valid").clone();
        let Proposal::Loan {item,..}=commitment.proposal else {unreachable!("only a loan is settled as one");};
        let (lender,borrower)=(commitment.created_by,commitment.recipient);
        let location=self.players[lender.index()].body.location;
        if commitment.obligations[0].status==OStatus::Pending {
            if self.items[item.index()].owner!=ItemOwner::Player(lender)||self.players[borrower.index()].unique_items.len()>=16 {return;}
            self.transfer_item(item,ItemOwner::Player(borrower));
            self.terminal_obligation(id,0,OStatus::Met);
            self.record_with_evidence(Receipt::BookLent {lender,borrower,book:item,loan:id},location,vec![crate::receipt::promise_reason(id)],None);
            return;
        }
        if commitment.obligations[0].status!=OStatus::Met||commitment.obligations[1].status!=OStatus::Pending {return;}
        if self.items[item.index()].owner!=ItemOwner::Player(borrower)||self.players[lender.index()].unique_items.len()>=16 {return;}
        if !self.loan_read(borrower,item)&&self.time<commitment.window.end {return;}
        self.transfer_item(item,ItemOwner::Player(lender));
        self.terminal_obligation(id,1,OStatus::Met);
        self.record_with_evidence(Receipt::BookReturned {borrower,lender,book:item,loan:id},location,vec![crate::receipt::promise_reason(id)],None);
    }

    // ── Errands ─────────────────────────────────────────────────────────────

    pub(crate) fn take_errand(&mut self,id:PlayerId,quest:QuestId)->Result<(),Failure> {
        let errand=self.content.errand(quest).filter(|errand|offered(errand)).ok_or(Failure::TargetUnavailable)?;
        let location=self.players[id.index()].body.location;
        if errand.giver!=location {return Err(Failure::NotAtLocation);}
        let player=&mut self.players[id.index()];
        if player.completed_quests.contains(&quest)||player.quests.contains(&quest) {return Err(Failure::InvalidParams);}
        // Whoever asks for a key says where one is to be had.
        let asked:Vec<ItemKindId>=errand.needs.iter().map(|(kind,_)|*kind).collect();
        player.quests.push(quest);player.quests.sort();
        self.record(Receipt::QuestTaken {quester:id,quest},location);
        for kind in asked {self.learn_key_source(id,kind,Source::Observed,Permille::ONE);}
        Ok(())
    }
    /// Hands over everything an errand asks for and takes what it pays: a book for
    /// each person who does it, a key, something for the pantry, col.
    pub(crate) fn turn_in_errand(&mut self,id:PlayerId,quest:QuestId)->Result<(),Failure> {
        let errand=self.content.errand(quest).ok_or(Failure::TargetUnavailable)?.clone();
        let location=self.players[id.index()].body.location;
        if errand.giver!=location {return Err(Failure::NotAtLocation);}
        if !self.players[id.index()].quests.contains(&quest) {return Err(Failure::InvalidParams);}
        if !self.holds_bill(id,&errand.needs) {return Err(Failure::MissingItems);}
        if errand.reward_book.is_some()&&self.players[id.index()].unique_items.len()>=16 {return Err(Failure::InvalidParams);}
        if self.players[id.index()].wallet.checked_add(errand.reward_col).is_none() {return Err(Failure::InvalidParams);}
        self.pay_bill(id,&errand.needs, crate::ledger::Loss::Quest)?;
        let player=&mut self.players[id.index()];
        player.quests.retain(|held|*held!=quest);player.completed_quests.push(quest);player.completed_quests.sort();
        player.wallet+=errand.reward_col;self.money_sources+=u64::from(errand.reward_col);self.ledger.money_source(crate::ledger::MoneySource::Quest,u64::from(errand.reward_col));self.note_group_earnings(id,errand.reward_col);
        let book=errand.reward_book.map(|book|self.hand_unique(id,book, crate::ledger::Source::Quest));
        self.record(Receipt::QuestCompleted {quester:id,reward:(book),quest},location);
        if let Some(key)=errand.reward_key {self.hand_key(id,key,location, crate::ledger::Source::Quest);}
        // Whoever has no room in the pantry for it goes without.
        if let Some(given)=errand.reward_ingredient {if self.add_graded(id,given,self.content.materials_rules.errand_grade,1, Some(crate::ledger::Source::Quest)).is_err() {self.ledger.item_source(given,crate::ledger::Source::Quest,1);self.ledger.item_loss(given,crate::ledger::Loss::Discarded,1);}}
        Ok(())
    }

    /// What a quest giver asks and gives, for a quest or an errand alike. An errand is
    /// told by the first thing it asks for and the one thing of its own it gives.
    pub(crate) fn task_status(&self,quest:QuestId,player:&Player)->a2_protocol::QuestStatus {
        let (accepted,completed)=(player.quests.contains(&quest),player.completed_quests.contains(&quest));
        match self.content.errand(quest) {
            Some(errand)=>{
                let (kind,qty)=errand.needs[0];
                a2_protocol::QuestStatus {quest,description:errand.title.clone(),location:errand.giver,needs:a2_protocol::ItemRequirement {kind,qty},reward:Content::errand_reward(errand).expect("an errand that is offered gives a thing"),accepted,completed}
            },
            None=>{let quest=&self.content.quests[quest.index()];a2_protocol::QuestStatus {quest:quest.id,description:quest.name.clone(),location:quest.location,needs:a2_protocol::ItemRequirement {kind:quest.needs,qty:quest.quantity},reward:quest.reward,accepted,completed}},
        }
    }
    /// The errands given at a place that can be told as a quest is: those that ask for
    /// something and give a thing of their own.
    pub(crate) fn errands_at(&self,location:LocationId)->impl Iterator<Item=QuestId>+'_ {
        self.content.errands_at(location).into_owned().into_iter().map(|errand|&self.content.errands[errand.index()]).filter(|errand|offered(errand)).map(|errand|self.content.errand_quest(errand.id))
    }

    // ── What a death takes with it ──────────────────────────────────────────

    /// What the dead knew and carried, once the rest of them is settled: a book left
    /// lying where they fell is lost until someone finds it, and a book none of the
    /// living has read now has no reader.
    pub(crate) fn books_after_death(&mut self,dead:PlayerId) {
        let location=self.players[dead.index()].body.location;
        let content=self.content.clone();
        let fallen:Vec<ItemId>=self.items.iter().filter(|item|item.owner==ItemOwner::Location(location)&&item.owners.last()==Some(&dead)&&content.items[item.kind.index()].kind==ItemKind::Book).map(|item|item.id).collect();
        for item in fallen {self.record(Receipt::BookLost {owner:dead,book:item},location);}
        let known=self.players[dead.index()].making.recipes.clone();
        if known.is_empty() {return;}
        let living=|recipe:&RecipeId|self.players.iter().any(|player|player.is_alive()&&player.making.recipes.binary_search(recipe).is_ok());
        let orphaned:Vec<ItemKindId>=content.books.iter().filter(|book|book.teaches.iter().any(|recipe|known.binary_search(recipe).is_ok())&&!book.teaches.iter().any(living)).map(|book|book.item).collect();
        for book in orphaned {self.record(Receipt::LastReaderDied {reader:dead,book_kind:book},location);}
    }
    /// The recipes of the pack that nobody living knows. A craft's own trade, which no
    /// book teaches, is known to whoever has the craft and is never among them.
    pub fn recipes_unknown(&self)->Vec<RecipeId> {
        let mut known=vec![false;self.content.recipes.len()];
        for player in self.players.iter().filter(|player|player.is_alive()) {for recipe in &player.making.recipes {known[recipe.index()]=true;}}
        known.iter().enumerate().filter(|(index,known)|!**known&&!self.content.trade_recipe(&self.content.recipes[*index])).map(|(index,_)|RecipeId(u16::try_from(index).expect("recipes fit an id"))).collect()
    }
}

fn offered(errand:&a2_content::ErrandDef)->bool {!errand.needs.is_empty()&&Content::errand_reward(errand).is_some()}

#[cfg(test)]
mod tests {
    use a2_content::runtime::ChronicleName;
    use super::*;
    use a2_base::Stock;
    use a2_content::runtime::FactName;
    use a2_protocol::{Act, Action, Turn};
    use crate::life::making::materials::tests::*;

    fn window_from(now:a2_base::SimTime,minutes:u32)->Window {Window {start:now,end:now.plus_minutes(minutes)}}
    fn smith(world:&mut World,id:PlayerId,proficiency:i32) {world.players[id.index()].slots[1]=Some(SMITHING);world.players[id.index()].proficiency.insert(SMITHING,Permille::new(proficiency));}
    fn accept(world:&mut World,to:PlayerId) {let message=*world.players[to.index()].standing.inbox.last().unwrap();world.reply(to,message,true).unwrap();}

    #[test]
    fn a_book_teaches_whoever_can_follow_it_and_is_only_a_thing_to_anyone_else() {
        let mut world=world();let me=PlayerId(0);
        let book=world.create_item(IRONWORK,me, crate::ledger::Source::Birth);
        assert_eq!(act(&mut world,me,Act::Read {item:book}),Err(Failure::MissingSkill),"the craft is not slotted");
        smith(&mut world,me,299);
        assert_eq!(act(&mut world,me,Act::Read {item:book}),Err(Failure::MissingSkill),"not practised enough to follow it");
        assert!(world.players[me.index()].making.recipes.is_empty());
        smith(&mut world,me,300);
        act(&mut world,me,Act::Read {item:book}).unwrap();
        assert_eq!(world.players[me.index()].making.recipes,[FALCHION]);
        // It says where the key it asks for comes from, as something read and not seen.
        let source=world.content.runtime.fact(FactName::KeySource).unwrap();
        let held=world.players[me.index()].beliefs.iter().find(|belief|belief.key.kind==source).expect("the book says where the key is had");
        assert_eq!((held.key.a,held.value,&held.source),(u32::from(AMBER.0),i32::from(HOLLOW.0),&Source::Book(book)));
        assert_eq!(told(&world,ChronicleName::BookRead).iter().map(|event|(event.item,event.value)).collect::<Vec<_>>(),[(Some(book),1)]);
        // Read again it teaches nothing new, and is not told again.
        act(&mut world,me,Act::Read {item:book}).unwrap();
        assert_eq!(told(&world,ChronicleName::BookRead).len(),1);
        assert_eq!(world.recipes_unknown(),[BLADE]);
        assert_eq!(act(&mut world,PlayerId(1),Act::Read {item:book}),Err(Failure::MissingItems),"it is not theirs to read");
    }

    #[test]
    fn a_shop_sells_its_books_and_a_counted_book_cannot_be_written_out() {
        let mut world=world();let me=PlayerId(0);
        let quoted=world.observe(me).here.vendors[0].stock.iter().find(|line|line.kind==PRIMER).expect("the shop shows its books").buy_price;
        assert_eq!(quoted,240);
        act(&mut world,me,Act::Buy {vendor:VendorId(0),item:PRIMER,qty:1}).unwrap();
        let primer=*world.players[me.index()].unique_items.last().unwrap();
        assert_eq!((world.items[primer.index()].kind,world.players[me.index()].wallet),(PRIMER,60));
        assert_eq!(told(&world,ChronicleName::BookBought).len(),1);
        // A shop's book may be copied onto a blank page by anyone patient. One of a counted few may not.
        world.players[me.index()].inventory.insert(PAGE,2);
        let counted=world.create_item(IRONWORK,me, crate::ledger::Source::Birth);
        assert!(world.may_copy(PRIMER)&&!world.may_copy(IRONWORK));
        assert_eq!(world.apply(me,Turn {acts:Vec::new(),action:Action::CopyGuide {item:counted}}).action_failure,Some(Failure::NotAllowedHere));
        assert_eq!(world.apply(me,Turn {acts:Vec::new(),action:Action::CopyGuide {item:primer}}).action_failure,None);
        world.complete_episode(me);
        let copies:Vec<ItemId>=world.players[me.index()].unique_items.iter().copied().filter(|item|world.items[item.index()].kind==PRIMER).collect();
        assert_eq!(copies.len(),2);
        assert_eq!((world.items[copies[1].index()].maker,world.players[me.index()].inventory.get(&PAGE)),(Some(me),Some(&1)));
        assert_eq!(told(&world,ChronicleName::BookCopied).iter().map(|event|event.item).collect::<Vec<_>>(),[Some(copies[1])]);
    }

    #[test]
    fn a_lesson_passes_one_recipe_to_someone_who_could_follow_it() {
        let mut world=world();let (teacher,pupil,other)=(PlayerId(0),PlayerId(1),PlayerId(2));
        smith(&mut world,teacher,500);world.learn_recipe(teacher,FALCHION);
        let hour=window_from(world.time,60);
        let lesson=|fee|Proposal::Lesson {recipe:FALCHION,fee,at:LocationId(0),window:hour.clone()};
        assert_eq!(world.propose(pupil,teacher,lesson(60),None),Err(Failure::InvalidParams),"only someone who knows it can offer it");
        assert_eq!(world.propose(teacher,pupil,Proposal::Lesson {recipe:FALCHION,fee:60,at:LocationId(0),window:window_from(world.time,59)},None),Err(Failure::InvalidParams),"a lesson takes its hour");
        // Offered to someone who could not follow it, the hour passes and nothing is learned or paid.
        world.propose(teacher,other,lesson(60),None).unwrap();accept(&mut world,other);
        smith(&mut world,pupil,300);
        world.propose(teacher,pupil,lesson(60),None).unwrap();accept(&mut world,pupil);
        world.settle_commitments(teacher);
        assert!(!world.knows_recipe(pupil,FALCHION),"not before the hour is out");
        world.time=hour.end;
        world.settle_commitments(teacher);
        assert!(world.knows_recipe(pupil,FALCHION)&&!world.knows_recipe(other,FALCHION));
        assert_eq!((world.players[teacher.index()].wallet,world.players[pupil.index()].wallet,world.players[other.index()].wallet),(360,240,300));
        assert_eq!(told(&world,ChronicleName::LessonGiven).iter().map(|event|(event.actors.clone(),event.value)).collect::<Vec<_>>(),[(vec![teacher,pupil],i32::from(FALCHION.0))]);
        let source=world.content.runtime.fact(FactName::KeySource).unwrap();
        assert!(world.players[pupil.index()].beliefs.iter().any(|belief|belief.key.kind==source&&belief.source==Source::Told(teacher)),"the teacher says what it asks for and where that is had");
        assert!(world.recipes_unknown().contains(&BLADE)&&!world.recipes_unknown().contains(&FALCHION));
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_loan_describes_its_book_to_both_controllers_before_custody_changes() {
        let mut world=world();let (lender,borrower)=(PlayerId(0),PlayerId(1));
        let book=world.create_item(PRIMER,lender,crate::ledger::Source::Birth);
        let afternoon=window_from(world.time,120);
        world.propose(lender,borrower,Proposal::Loan {item:book,at:LocationId(0),window:afternoon},None).unwrap();
        let commitment=*world.players[borrower.index()].standing.commitments.last().unwrap();
        let check=|world:&World| {
            let external=world.observe(borrower);
            let projection=world.observe_projection(borrower,world.players[borrower.index()].mind.status());
            let native=world.borrow_frozen_projection(borrower,&projection,world.players[borrower.index()].mind.status()).into_observation();
            assert_eq!(native,external);
            let offered=&external.commitments.iter().find(|row|row.id==commitment).unwrap().offered_items;
            assert_eq!(offered.iter().map(|item|(item.item,item.kind)).collect::<Vec<_>>(),vec![(book,PRIMER)]);
            assert!(world.observe(PlayerId(2)).commitments.iter().flat_map(|row|&row.offered_items).all(|item|item.item!=book),"an unrelated person does not receive the offer's metadata");
        };
        check(&world);
        assert_eq!(world.items[book.index()].owner,ItemOwner::Player(lender));
        accept(&mut world,borrower);world.settle_commitments(lender);
        assert_eq!(world.items[book.index()].owner,ItemOwner::Player(borrower));
        check(&world);
    }

    #[test]
    fn a_book_lent_is_handed_over_and_comes_back_once_it_is_read() {
        let mut world=world();let (lender,borrower)=(PlayerId(0),PlayerId(1));
        let book=world.create_item(PRIMER,lender, crate::ledger::Source::Birth);
        smith(&mut world,borrower,0);
        let afternoon=window_from(world.time,120);
        assert_eq!(world.propose(borrower,lender,Proposal::Loan {item:book,at:LocationId(0),window:afternoon.clone()},None),Err(Failure::MissingItems),"only its holder can lend it");
        world.propose(lender,borrower,Proposal::Loan {item:book,at:LocationId(0),window:afternoon.clone()},None).unwrap();accept(&mut world,borrower);
        world.settle_commitments(lender);
        assert_eq!(world.items[book.index()].owner,ItemOwner::Player(borrower));
        world.settle_commitments(lender);
        assert_eq!(world.items[book.index()].owner,ItemOwner::Player(borrower),"it is kept until it has been read or the afternoon is over");
        act(&mut world,borrower,Act::Read {item:book}).unwrap();
        world.settle_commitments(borrower);
        assert_eq!(world.items[book.index()].owner,ItemOwner::Player(lender));
        assert!(world.knows_recipe(borrower,BLADE)&&!world.knows_recipe(lender,BLADE));
        assert_eq!((told(&world,ChronicleName::BookLent).len(),told(&world,ChronicleName::BookReturned).len()),(1,1));
        let commitment=*world.players[lender.index()].standing.commitments.last().unwrap();
        assert!(world.standing.commitments.get(commitment.index()).expect("commitment ID is valid").obligations.iter().all(|duty|duty.status==OStatus::Met));
        world.validate_invariants().unwrap();
    }

    #[test]
    fn an_errand_is_paid_from_stock_and_gives_its_book_to_each_who_does_it() {
        let mut world=world();let me=PlayerId(0);
        let errand=world.content.errand_quest(ErrandId(0));
        let offered=world.observe(me).here.quest_givers;
        assert_eq!(offered.iter().map(|quest|(quest.quest,quest.description.clone(),quest.needs.kind,quest.needs.qty,quest.reward)).collect::<Vec<_>>(),[(errand,"Hides for the Tanner".to_owned(),HIDE,10,PRIMER)]);
        assert_eq!(act(&mut world,me,Act::TurnIn {quest:errand}),Err(Failure::InvalidParams),"it has not been taken");
        act(&mut world,me,Act::TakeQuest {quest:errand}).unwrap();
        assert_eq!(act(&mut world,me,Act::TakeQuest {quest:errand}),Err(Failure::InvalidParams));
        world.add_stock(me,Stock::Hide,9, Some(crate::ledger::Source::Birth)).unwrap();
        assert_eq!(act(&mut world,me,Act::TurnIn {quest:errand}),Err(Failure::MissingItems));
        world.add_stock(me,Stock::Hide,3, Some(crate::ledger::Source::Birth)).unwrap();
        act(&mut world,me,Act::TurnIn {quest:errand}).unwrap();
        let player=&world.players[me.index()];
        assert_eq!((player.making.stocks[Stock::Hide.index()],player.wallet,player.completed_quests.clone(),player.quests.clone()),(2,340,vec![errand],Vec::new()));
        assert_eq!(player.unique_items.iter().map(|item|world.items[item.index()].kind).collect::<Vec<_>>(),[ItemKindId(0),PRIMER]);
        assert!(world.observe(me).me.quests.iter().any(|quest|quest.quest==errand&&quest.completed));
        assert_eq!(act(&mut world,me,Act::TakeQuest {quest:errand}),Err(Failure::InvalidParams),"it is done once");
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_death_leaves_its_books_lying_and_may_leave_a_book_without_a_reader() {
        let mut world=world();let (reader,other,finder)=(PlayerId(0),PlayerId(1),PlayerId(2));
        smith(&mut world,reader,400);smith(&mut world,other,400);
        let book=world.create_item(IRONWORK,reader, crate::ledger::Source::Birth);
        act(&mut world,reader,Act::Read {item:book}).unwrap();
        world.learn_recipe(other,BLADE);
        world.players[reader.index()].body.location=HOLLOW;world.players[reader.index()].body.hp=0;
        world.die(reader,HOLLOW,&[],&[],&[],crate::state::DeathCause::Unknown);
        assert_eq!(world.items[book.index()].owner,ItemOwner::Location(HOLLOW));
        assert_eq!(told(&world,ChronicleName::BookLost).iter().map(|event|event.item).collect::<Vec<_>>(),[Some(book)]);
        assert_eq!(told(&world,ChronicleName::LastReaderDied).iter().map(|event|(event.actors.clone(),event.value)).collect::<Vec<_>>(),[(vec![reader],i32::from(IRONWORK.0))]);
        assert_eq!(world.recipes_unknown(),[FALCHION],"what only the dead knew, nobody knows");
        // The book is still in the world, for whoever searches where it fell.
        world.search_place(finder,HOLLOW,EpisodeId(9));
        assert_eq!(world.items[book.index()].owner,ItemOwner::Player(finder));
        assert_eq!(told(&world,ChronicleName::BookFound).iter().map(|event|(event.actors.clone(),event.item)).collect::<Vec<_>>(),[(vec![finder],Some(book))]);
        // Someone whose book still has a living reader leaves no such gap.
        world.players[other.index()].body.hp=0;
        world.die(other,LocationId(0),&[],&[],&[],crate::state::DeathCause::Unknown);
        assert_eq!(told(&world,ChronicleName::LastReaderDied).len(),2,"the primer's only reader has died too");
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_third_skill_is_slotted_only_from_the_level_that_opens_it() {
        let mut world=world();let me=PlayerId(0);
        world.players[me.index()].body.level=5;
        assert_eq!(act(&mut world,me,Act::SetSkillSlot {slot:2,skill:SEARCHING}),Err(Failure::InvalidParams));
        act(&mut world,me,Act::SetSkillSlot {slot:1,skill:SMITHING}).unwrap();
        world.players[me.index()].body.level=6;
        assert_eq!(act(&mut world,me,Act::SetSkillSlot {slot:2,skill:SMITHING}),Err(Failure::InvalidParams),"a skill is slotted once");
        act(&mut world,me,Act::SetSkillSlot {slot:2,skill:SEARCHING}).unwrap();
        assert_eq!(world.players[me.index()].slots,[Some(SkillId(0)),Some(SMITHING),Some(SEARCHING)]);
        assert_eq!(world.observe(me).me.skills.iter().map(|held|(held.slot,held.skill)).collect::<Vec<_>>(),[(0,SkillId(0)),(1,SMITHING),(2,SEARCHING)]);
        assert_eq!(act(&mut world,me,Act::SetSkillSlot {slot:3,skill:SEARCHING}),Err(Failure::InvalidParams));
        world.validate_invariants().unwrap();
    }
}

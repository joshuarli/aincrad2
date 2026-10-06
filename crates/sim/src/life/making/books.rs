//! What is known about making and how it passes between people: books read, bought,
//! lent and copied, lessons, and the errands that pay in a book, a key or an ingredient.

use a2_base::ids::*;
use a2_base::{Permille, SimTime};
use a2_content::runtime::{ChronicleName, RelRuleName};
use a2_content::{Content, ItemKind};
use a2_protocol::{Bundle, Failure, Good, Proposal, Window};
use crate::state::*;
use crate::World;

/// The grade of what an errand pays in kind: good, neither the best nor the worst of it.
const ERRAND_GRADE:u8=3;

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
        let confidence=Permille::new(i32::from(self.content.tuning.confidence_tell));
        let keys:Vec<ItemKindId>=teaches.iter().flat_map(|recipe|self.content.recipes[recipe.index()].keys.iter().map(|(key,_)|*key)).collect();
        for key in keys {self.learn_key_source(id,key,Source::Book(item),confidence);}
        if learned>0 {self.record(ChronicleName::BookRead,vec![id],self.players[id.index()].body.location,Some(item),None,learned);}
        Ok(())
    }
    /// What a shop charges for a book it sells that is not on its shelves with its other stock.
    pub(crate) fn shop_book_price(&self,vendor:VendorId,item:ItemKindId)->Option<u16> {
        self.content.books_sold(vendor).find(|(book,_)|book.item==item).map(|(_,price)|price)
    }
    pub(crate) fn note_book_bought(&mut self,id:PlayerId,item:ItemId) {
        if self.content.items[self.items[item.index()].kind.index()].kind==ItemKind::Book {self.record(ChronicleName::BookBought,vec![id],self.players[id.index()].body.location,Some(item),None,0);}
    }
    /// A book that passed from one person to another for col.
    pub(crate) fn note_books_sold(&mut self,seller:PlayerId,buyer:PlayerId,give:&Bundle,commitment:CommitmentId,payment:i32) {
        let location=self.players[seller.index()].body.location;
        for good in &give.goods {
            if let Good::Item {item}=good&&self.content.items[self.items[item.index()].kind.index()].kind==ItemKind::Book {self.record(ChronicleName::BookSold,vec![seller,buyer],location,Some(*item),Some(commitment),payment);}
        }
    }

    // ── Lessons ─────────────────────────────────────────────────────────────

    fn lesson_possible(&self,teacher:PlayerId,pupil:PlayerId,recipe:RecipeId)->Result<(),Failure> {
        if recipe.index()>=self.content.recipes.len() {return Err(Failure::InvalidParams);}
        if !self.knows_recipe(teacher,recipe)||self.knows_recipe(pupil,recipe) {return Err(Failure::InvalidParams);}
        if !self.can_learn(pupil,recipe) {return Err(Failure::MissingSkill);}
        Ok(())
    }
    /// A lesson is the time it takes: both are to be at the place from the start of
    /// the window, and the recipe is the pupil's once they have been there together
    /// for as long as a lesson lasts.
    pub(crate) fn lesson_proposal(&mut self,teacher:PlayerId,pupil:PlayerId,recipe:RecipeId,fee:u32,at:LocationId,window:&Window)->Result<(),Failure> {
        // What the pupil knows and could follow is theirs to weigh: it is not the teacher's to know before asking.
        if recipe.index()>=self.content.recipes.len()||!self.knows_recipe(teacher,recipe) {return Err(Failure::InvalidParams);}
        if fee>i32::MAX as u32||window.end.0.saturating_sub(window.start.0)<u32::from(self.content.materials_rules.lesson_minutes) {return Err(Failure::InvalidParams);}
        let duty=|who,duty|Obligation {who,duty,status:OStatus::Pending};
        let obligations=vec![duty(teacher,Duty::BePresent),duty(pupil,Duty::BePresent),duty(pupil,Duty::Pay(fee))];
        self.commit_proposal(teacher,pupil,Proposal::Lesson {recipe,fee,at,window:window.clone()},(window.clone(),Some(at),obligations),None)
    }
    pub(crate) fn settle_lesson(&mut self,id:CommitmentId) {
        let commitment=self.commitments[id.index()].clone();
        let Proposal::Lesson {recipe,fee,..}=commitment.proposal else {unreachable!("only a lesson is settled as one");};
        let (teacher,pupil)=(commitment.created_by,commitment.recipient);
        if self.time<commitment.window.start.plus_minutes(u32::from(self.content.materials_rules.lesson_minutes)) {return;}
        // Both came. What is left is the pupil's to pay, unless there is no longer anything to teach.
        self.terminal_obligation(id,0,OStatus::Met);self.terminal_obligation(id,1,OStatus::Met);
        if self.lesson_possible(teacher,pupil,recipe).is_err() {self.terminal_obligation(id,2,OStatus::Void);return;}
        if self.players[pupil.index()].wallet<fee {return;}
        self.players[pupil.index()].wallet-=fee;
        self.players[teacher.index()].wallet=self.players[teacher.index()].wallet.checked_add(fee).expect("wallet overflow");
        self.learn_recipe(pupil,recipe);
        let keys:Vec<ItemKindId>=self.content.recipes[recipe.index()].keys.iter().map(|(key,_)|*key).collect();
        let confidence=Permille::new(i32::from(self.content.tuning.confidence_tell));
        for key in keys {self.learn_key_source(pupil,key,Source::Told(teacher),confidence);}
        self.terminal_obligation(id,2,OStatus::Met);
        let event=self.record(ChronicleName::LessonGiven,vec![teacher,pupil],self.players[teacher.index()].body.location,None,Some(id),i32::from(recipe.0));
        self.relation_effect(pupil,teacher,RelRuleName::TaughtMe,event,Some(id));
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
        let commitment=self.commitments[id.index()].clone();
        let Proposal::Loan {item,..}=commitment.proposal else {unreachable!("only a loan is settled as one");};
        let (lender,borrower)=(commitment.created_by,commitment.recipient);
        let location=self.players[lender.index()].body.location;
        if commitment.obligations[0].status==OStatus::Pending {
            if self.items[item.index()].owner!=ItemOwner::Player(lender)||self.players[borrower.index()].unique_items.len()>=16 {return;}
            self.transfer_item(item,ItemOwner::Player(borrower));
            self.terminal_obligation(id,0,OStatus::Met);
            self.record(ChronicleName::BookLent,vec![lender,borrower],location,Some(item),Some(id),0);
            return;
        }
        if commitment.obligations[0].status!=OStatus::Met||commitment.obligations[1].status!=OStatus::Pending {return;}
        if self.items[item.index()].owner!=ItemOwner::Player(borrower)||self.players[lender.index()].unique_items.len()>=16 {return;}
        if !self.loan_read(borrower,item)&&self.time<commitment.window.end {return;}
        self.transfer_item(item,ItemOwner::Player(lender));
        self.terminal_obligation(id,1,OStatus::Met);
        self.record(ChronicleName::BookReturned,vec![borrower,lender],location,Some(item),Some(id),0);
    }

    // ── Errands ─────────────────────────────────────────────────────────────

    pub(crate) fn take_errand(&mut self,id:PlayerId,quest:QuestId)->Result<(),Failure> {
        let errand=self.content.errand(quest).filter(|errand|offered(errand)).ok_or(Failure::TargetUnavailable)?;
        let location=self.players[id.index()].body.location;
        if errand.giver!=location {return Err(Failure::NotAtLocation);}
        let player=&mut self.players[id.index()];
        if player.completed_quests.contains(&quest)||player.quests.contains(&quest) {return Err(Failure::InvalidParams);}
        player.quests.push(quest);player.quests.sort();
        self.record(ChronicleName::QuestTaken,vec![id],location,None,None,i32::from(quest.0));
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
        self.pay_bill(id,&errand.needs)?;
        let player=&mut self.players[id.index()];
        player.quests.retain(|held|*held!=quest);player.completed_quests.push(quest);player.completed_quests.sort();
        player.wallet+=errand.reward_col;self.money_sources+=u64::from(errand.reward_col);
        let book=errand.reward_book.map(|book|self.hand_unique(id,book));
        self.record(ChronicleName::QuestCompleted,vec![id],location,book,None,i32::from(quest.0));
        if let Some(key)=errand.reward_key {self.hand_key(id,key,location);}
        // Whoever has no room in the pantry for it goes without.
        if let Some(given)=errand.reward_ingredient {let _=self.add_graded(id,given,ERRAND_GRADE,1);}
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
        self.content.errands.iter().filter(move |errand|errand.giver==location&&offered(errand)).map(|errand|self.content.errand_quest(errand.id))
    }

    // ── What a death takes with it ──────────────────────────────────────────

    /// What the dead knew and carried, once the rest of them is settled: a book left
    /// lying where they fell is lost until someone finds it, and a book none of the
    /// living has read now has no reader.
    pub(crate) fn books_after_death(&mut self,dead:PlayerId) {
        let location=self.players[dead.index()].body.location;
        let content=self.content.clone();
        let fallen:Vec<ItemId>=self.items.iter().filter(|item|item.owner==ItemOwner::Location(location)&&item.owners.last()==Some(&dead)&&content.items[item.kind.index()].kind==ItemKind::Book).map(|item|item.id).collect();
        for item in fallen {self.record(ChronicleName::BookLost,vec![dead],location,Some(item),None,0);}
        let known=self.players[dead.index()].making.recipes.clone();
        if known.is_empty() {return;}
        let living=|recipe:&RecipeId|self.players.iter().any(|player|player.is_alive()&&player.making.recipes.binary_search(recipe).is_ok());
        let orphaned:Vec<ItemKindId>=content.books.iter().filter(|book|book.teaches.iter().any(|recipe|known.binary_search(recipe).is_ok())&&!book.teaches.iter().any(living)).map(|book|book.item).collect();
        for book in orphaned {self.record(ChronicleName::LastReaderDied,vec![dead],location,None,None,i32::from(book.0));}
    }
    /// The recipes of the pack that nobody living knows.
    pub fn recipes_unknown(&self)->Vec<RecipeId> {
        let mut known=vec![false;self.content.recipes.len()];
        for player in self.players.iter().filter(|player|player.is_alive()) {for recipe in &player.making.recipes {known[recipe.index()]=true;}}
        known.iter().enumerate().filter(|(_,known)|!**known).map(|(index,_)|RecipeId(u16::try_from(index).expect("recipes fit an id"))).collect()
    }
}

fn offered(errand:&a2_content::ErrandDef)->bool {!errand.needs.is_empty()&&Content::errand_reward(errand).is_some()}
/// When a lesson or a loan proposed now would run: from now, for as long as it takes.
pub fn window_from(now:SimTime,minutes:u16)->Window {Window {start:now,end:now.plus_minutes(u32::from(minutes))}}
/// What `content` says a book is, for anything that holds one.
pub fn is_book(content:&Content,kind:ItemKindId)->bool {content.items[kind.index()].kind==ItemKind::Book}

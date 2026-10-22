//! Reading a line of the page as words: its date, the clock it states, the people it names, its
//! shape with names and figures taken out, and whether it counts with a figure or a quantity word.
use a2_base::ids::PlayerId;
use a2_analysis::history;
use crate::storage::SavedRun;

/// The words that stand in for a figure. A line that says "several" or "thousands" has a number
/// in its record and tells it to nobody.
const NUMBER_WORDS:&[&str]=&["zero","one","two","three","four","five","six","seven","eight","nine","ten","eleven","twelve","thirteen","fourteen","fifteen","sixteen","seventeen","eighteen","nineteen","twenty","thirty","forty","fifty","sixty","seventy","eighty","ninety","hundred","thousand"];
const EXACT_QUANTITY_WORDS:&[&str]=&["once","twice"];
const FOG_WORDS:&[&str]=&["several","many","dozens","hundreds","thousands","again and again"];

fn word_boundary(text:&str,start:usize,end:usize)->bool {
    !text[..start].chars().next_back().is_some_and(char::is_alphanumeric)&&!text[end..].chars().next().is_some_and(char::is_alphanumeric)
}

/// Whether a line says an exact count in words.
pub fn has_quantity_word(line:&str)->bool {
    let lower=line.to_lowercase();
    NUMBER_WORDS.iter().chain(EXACT_QUANTITY_WORDS).any(|word|lower.match_indices(word).any(|(at,found)|{
        if lower.len()!=line.len()||!word_boundary(&lower,at,at+found.len()) {return false;}
        let before=line[..at].trim_end().rsplit(|letter:char|!letter.is_alphanumeric()).next().unwrap_or("");
        let after=line[at+found.len()..].trim_start();
        let prior=line[..at].split_whitespace().last().unwrap_or("").trim_matches(|letter:char|!letter.is_alphanumeric());
        !(before.eq_ignore_ascii_case("every")||*word=="one"&&(after.starts_with("by one")||after.starts_with("of ")||after.starts_with("another"))||line[at..at+found.len()].chars().next().is_some_and(char::is_uppercase)&&prior.chars().next().is_some_and(char::is_uppercase))
    }))
}

pub fn is_number_word(word:&str)->bool {NUMBER_WORDS.contains(&word.to_lowercase().as_str())}

/// Whether a line says a quantity in a word that stands in for a figure its record holds: the fog
/// of "several conversations" and "hundreds of col". An exact count ("twice", "11 times") is not.
pub fn has_fog_word(line:&str)->bool {
    let lower=line.to_lowercase();
    FOG_WORDS.iter().any(|word|lower.match_indices(word).any(|(at,found)|lower.len()==line.len()&&word_boundary(&lower,at,at+found.len())))
}

/// The day a stage line is dated, and the clock it states between the day and the colon:
/// `Day 22, at midday: ...` is day 22 at midday, `Day 5: ...` is day 5 with no clock.
pub fn dated(line:&str)->Option<(u32,Option<&str>,&str)> {
    let rest=line.strip_prefix("Day ")?;
    let digits=rest.find(|letter:char|!letter.is_ascii_digit())?;
    let day=rest[..digits].parse().ok()?;
    let after=&rest[digits..];
    if let Some(body)=after.strip_prefix(": ") {return Some((day,None,body));}
    let (clock,body)=after.strip_prefix(", ")?.split_once(": ")?;
    Some((day,Some(clock),body))
}

/// The sentences of a line: it is cut where a stop is followed by a space and a capital, a figure
/// or a quotation, and at the bars and dots that separate the cells of a row.
pub fn sentences(line:&str)->Vec<String> {
    let mut out=Vec::new();let mut current=String::new();
    let chars:Vec<char>=line.chars().collect();
    let mut at=0;
    while at<chars.len() {
        let letter=chars[at];
        if letter==' '&&matches!(chars.get(at+1),Some('|'|'·'))&&chars.get(at+2)==Some(&' ') {
            out.push(std::mem::take(&mut current));at+=3;continue;
        }
        current.push(letter);
        if matches!(letter,'.'|'!'|'?')&&chars.get(at+1)==Some(&' ')&&chars.get(at+2).is_some_and(|next|next.is_uppercase()||next.is_ascii_digit()||*next=='"'||*next=='“') {
            out.push(std::mem::take(&mut current));at+=2;continue;
        }
        at+=1;
    }
    out.push(current);
    out.into_iter().map(|sentence|sentence.trim().to_owned()).filter(|sentence|!sentence.is_empty()).collect()
}

/// A line's shape: the words it is made of with every capitalised run (a name, a place, a title)
/// and every figure taken out, so that two lines of one pattern about different people are alike.
pub fn skeleton(line:&str)->String {
    const COMMON_STARTS:&[&str]=&["The","A","An","It","They","Their","There","Then","He","She","We","I","And","But","Between","Even","After","Before","By","In","At","On","With","Nobody","Nothing","No","Day","Days"];
    let mut out=String::new();let mut masked=false;
    for (index,word) in line.split_whitespace().enumerate() {
        let bare=word.trim_matches(|letter:char|!letter.is_alphanumeric());
        let upper=bare.chars().next().is_some_and(char::is_uppercase);
        if bare.chars().next().is_some_and(|letter|letter.is_ascii_digit()) {
            if !out.ends_with('#') {out.push('#');out.push(' ');}
            masked=false;continue;
        }
        if upper&&!(index==0&&COMMON_STARTS.contains(&bare)) {
            if !masked {out.push('§');out.push(' ');}
            masked=true;continue;
        }
        masked=false;
        out.push_str(&word.to_lowercase());out.push(' ');
    }
    out.trim().to_owned()
}

/// A line's shape with its numbers taken out as well as its names: the figures and the number
/// words, so that "twice" and "5 times" are one count and two lines that differ only in how many are one line.
pub fn masked(line:&str)->String {
    const COUNT_WORDS:&[&str]=&["once","twice","thrice","two","three","four","five","six","seven","eight","nine","ten","eleven","twelve"];
    let mut out=String::new();
    for word in skeleton(line).split_whitespace() {
        let bare=word.trim_matches(|letter:char|!letter.is_alphanumeric());
        if COUNT_WORDS.contains(&bare) {if !out.ends_with('#') {out.push_str("# ");}} else {out.push_str(word);out.push(' ');}
    }
    out.trim().to_owned()
}

/// The capitalised runs of a line (names, places, titles) in the order it says them, as the
/// shape of a line masks them. A run is the words from one capital to the next lowercase word.
pub fn capital_runs(line:&str)->Vec<String> {
    const COMMON_STARTS:&[&str]=&["The","A","An","It","They","Their","There","Then","He","She","We","I","And","But","Between","Even","After","Before","By","In","At","On","With","Nobody","Nothing","No","Day","Days"];
    let mut runs=Vec::<String>::new();let mut open=false;
    for (index,word) in line.split_whitespace().enumerate() {
        let bare=word.trim_matches(|letter:char|!letter.is_alphanumeric());
        let upper=bare.chars().next().is_some_and(char::is_uppercase);
        if upper&&!(index==0&&COMMON_STARTS.contains(&bare)) {
            if open {if let Some(run)=runs.last_mut() {run.push(' ');run.push_str(bare);}} else {runs.push(bare.to_owned());}
            open=true;
        } else {open=false;}
    }
    runs
}

/// Everybody who has a name in a run, longest name first, so that a name is read whole.
pub struct Names {all:Vec<(String,PlayerId)>}

impl Names {
    pub fn of(saved:&SavedRun)->Self {Self::from_world(&saved.world,&saved.content)}
    pub fn from_world(world:&a2_sim::World,content:&a2_content::Content)->Self {
        let mut all:Vec<_>=world.players.iter().map(|player|(history::player_name(world,content,player.id).to_owned(),player.id)).filter(|(name,_)|!name.is_empty()).collect();
        all.sort_by_key(|(name,id)|(std::cmp::Reverse(name.len()),*id));
        Self {all}
    }
    #[cfg(test)]
    pub fn fixed(names:&[(&str,u32)])->Self {
        let mut all:Vec<_>=names.iter().map(|(name,id)|((*name).to_owned(),PlayerId(*id))).collect();
        all.sort_by_key(|(name,id)|(std::cmp::Reverse(name.len()),*id));
        Self {all}
    }
    pub fn name_of(&self,id:PlayerId)->Option<&str> {self.all.iter().find(|(_,known)|*known==id).map(|(name,_)|name.as_str())}
    /// The people a line names, in the order it names them, each once.
    pub fn in_line(&self,line:&str)->Vec<PlayerId> {
        let mut taken=vec![false;line.len()];let mut found=Vec::<(usize,PlayerId)>::new();
        for (name,id) in &self.all {
            for (at,_) in line.match_indices(name.as_str()) {
                let end=at+name.len();
                if !word_boundary(line,at,end)||taken[at..end].iter().any(|taken|*taken) {continue;}
                taken[at..end].fill(true);
                if !found.iter().any(|(_,known)|known==id) {found.push((at,*id));}
            }
        }
        found.sort();found.into_iter().map(|(_,id)|id).collect()
    }
    /// Whether a line names this person.
    pub fn names(&self,line:&str,id:PlayerId)->bool {self.in_line(line).contains(&id)}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_counts_are_found_whole_and_a_word_that_holds_one_is_not() {
        assert!(has_quantity_word("Once, in Tolbana, they won")&&has_quantity_word("They mourned three people"));
        assert!(!has_quantity_word("thousands of conversations")&&!has_quantity_word("They lost their nerve several times, again and again")&&!has_quantity_word("a manyfold house and a twiceborn child, someone's stonce")&&!has_quantity_word("fought 5 fights"));
    }

    #[test]
    fn exact_count_words_are_shared_by_count_readers() {
        assert!(is_number_word("three")&&is_number_word("TWENTY")&&!is_number_word("thrice"));
    }

    #[test]
    fn exact_count_reading_ignores_pronouns_and_name_words() {
        assert!(!has_quantity_word("Turned down proposals from Hina and Hayato, every one of whom had broken their word first"));
        assert!(!has_quantity_word("They married Harry One in Town of Beginnings"));
        assert!(!has_quantity_word("One of them broke their word"));
        assert!(has_quantity_word("One proposal broke their word")&&has_quantity_word("They lost one fight")&&has_quantity_word("They fought three times"));
        assert!(!has_quantity_word("They married Harry Two in Town of Beginnings"));
    }

    #[test]
    fn fog_is_a_word_for_a_quantity_and_an_exact_count_is_not() {
        assert!(has_fog_word("Hundreds of conversations")&&has_fog_word("Lost their nerve several times")&&has_fog_word("it came again and again"));
        assert!(!has_fog_word("Broke their word twice")&&!has_fog_word("Lost money 11 times")&&!has_fog_word("a manyfold house"));
    }

    #[test]
    fn a_line_is_cut_into_sentences_at_stops_and_cell_marks() {
        assert_eq!(sentences("Kibaou won. Then Dale ran, 3 times. 5 died. \"No,\" he said | 8 wood · 1 fittings"),["Kibaou won.","Then Dale ran, 3 times.","5 died.","\"No,\" he said","8 wood","1 fittings"]);
        assert_eq!(sentences("It cost 1.5 col, and Mr. smith left"),["It cost 1.5 col, and Mr. smith left"]);
    }

    #[test]
    fn a_stage_line_gives_its_day_and_its_clock() {
        assert_eq!(dated("Day 22, at midday: Lind died."),Some((22,Some("at midday"),"Lind died.")));
        assert_eq!(dated("Day 5: They met."),Some((5,None,"They met.")));
        assert_eq!(dated("Days 4–8 | They met"),None);
        assert_eq!(dated("Day 30, Urbus: Jiro Abe stood over Lind"),Some((30,Some("Urbus"),"Jiro Abe stood over Lind")));
    }

    #[test]
    fn two_lines_of_one_pattern_share_a_shape_and_two_patterns_do_not() {
        assert_eq!(skeleton("Kibaou led the company at Illfang's Chamber on day 31"),skeleton("Daichi Yamada led the company at Bullbous Den on day 34"));
        assert_ne!(skeleton("Kibaou led the company at Illfang's Chamber"),skeleton("Kibaou was bleeding out at Illfang's Chamber"));
        assert_eq!(skeleton("The wolf bit Kibaou"),"the wolf bit §");
    }

    #[test]
    fn capital_runs_are_the_names_a_line_says_in_order() {
        assert_eq!(capital_runs("Mio Tanaka stood over Dale at Illfang's Chamber"),["Mio Tanaka","Dale","Illfang's Chamber"]);
        assert_eq!(capital_runs("The wolf bit them"),Vec::<String>::new());
    }

    #[test]
    fn a_name_is_read_whole_and_a_longer_name_wins() {
        let names=Names::fixed(&[("Mio",1),("Mio Tanaka",2),("Dale",3)]);
        assert_eq!(names.in_line("Mio Tanaka stood over Dale, and Mio wept. Dalek too."),[PlayerId(2),PlayerId(3),PlayerId(1)]);
    }
}

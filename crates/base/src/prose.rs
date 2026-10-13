//! Grammar that a template cannot know, because the word after it is filled in later.

/// Words that begin with a vowel letter but a consonant sound, so they take "a".
const CONSONANT_SOUND:[&str;8]=["one","once","use","usu","uni","uti","eu","ubiq"];
/// Words that begin with a consonant letter but a vowel sound, so they take "an".
const VOWEL_SOUND:[&str;5]=["hour","honest","honor","honour","heir"];

/// A whole number with its thousands set apart by commas: 1,203, and -1,203 below zero.
pub fn grouped(value:i64)->String {
    let digits=value.unsigned_abs().to_string();
    let mut out=String::with_capacity(digits.len()+digits.len()/3+1);
    if value<0 {out.push('-');}
    for (at,digit) in digits.chars().enumerate() {
        if at>0&&(digits.len()-at)%3==0 {out.push(',');}
        out.push(digit);
    }
    out
}

/// Whether a word is said with a vowel first. A figure is said by its first spoken sound:
/// eight, eleven, eighteen and their hundreds begin with a vowel.
/// A count in words up to twelve, and in figures past that.
pub fn number_word(count: usize) -> String {
    const WORDS: [&str; 13] = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    WORDS.get(count).map_or_else(|| count.to_string(), |word| (*word).to_owned())
}

pub fn takes_an(word:&str)->bool {
    let word=word.trim_start_matches(['"','\'','(']);
    let lower=word.to_lowercase();
    let mut chars=lower.chars();
    let Some(first)=chars.next() else {return false;};
    if first.is_ascii_digit() {
        let figure:String=lower.chars().take_while(char::is_ascii_digit).collect();
        // Eight, eleven and eighteen begin with a vowel, and so do eleven hundred and eighteen hundred.
        return figure.starts_with('8')||matches!(figure.as_str(),"11"|"18"|"1100"|"1800");
    }
    if VOWEL_SOUND.iter().any(|stem|lower.starts_with(stem)) {return true;}
    if !matches!(first,'a'|'e'|'i'|'o'|'u') {return false;}
    !CONSONANT_SOUND.iter().any(|stem|lower.starts_with(stem))
}

/// `literal` with an "a" or "an" that ends it made to agree with `noun`, the word that
/// will follow it: for a template whose noun is filled in after the literal is written.
pub fn agree_trailing(literal:&str,noun:&str)->String {
    let trimmed=literal.strip_suffix(' ').unwrap_or(literal);
    let (before,article)=match trimmed.rfind(|letter:char|!letter.is_alphanumeric()) {Some(at)=>trimmed.split_at(at+trimmed[at..].chars().next().map_or(1,char::len_utf8)),None=>("",trimmed)};
    if trimmed.len()==literal.len()||!matches!(article,"a"|"A"|"an"|"An") {return literal.to_owned();}
    let capital=article.starts_with('A');
    format!("{before}{} ",match (takes_an(noun),capital) {(true,false)=>"an",(true,true)=>"An",(false,false)=>"a",(false,true)=>"A"})
}

/// `text` with every "a" and "an" made to agree with the word after it. A word that is
/// only the letter, such as the "A" of a grade, is left alone when it is followed by
/// nothing that reads as a word.
pub fn agree_articles(text:&str)->String {
    let mut out=String::with_capacity(text.len());
    let mut rest=text;
    while !rest.is_empty() {
        // The next run of letters, taken whole so "have" and "a" are told apart.
        let start=rest.find(|letter:char|letter.is_alphanumeric()).unwrap_or(rest.len());
        out.push_str(&rest[..start]);
        rest=&rest[start..];
        if rest.is_empty() {break;}
        let end=rest.find(|letter:char|!(letter.is_alphanumeric()||letter=='\'')).unwrap_or(rest.len());
        let (word,after)=rest.split_at(end);
        let article=matches!(word,"a"|"A"|"an"|"An");
        // Only a single space joins an article to its noun.
        let next=after.strip_prefix(' ').filter(|next|next.chars().next().is_some_and(|letter|letter.is_alphanumeric()||matches!(letter,'"'|'\''|'(')));
        match (article,next) {
            (true,Some(next))=>{
                let noun=next.split(|letter:char|letter==' '||letter==','||letter=='.'||letter==';'||letter==':').next().unwrap_or(next);
                let capital=word.starts_with(|letter:char|letter.is_uppercase());
                out.push_str(match (takes_an(noun),capital) {(true,false)=>"an",(true,true)=>"An",(false,false)=>"a",(false,true)=>"A"});
            },
            _=>out.push_str(word),
        }
        rest=after;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::agree_articles;

    #[test]
    fn an_article_takes_the_sound_of_the_word_after_it() {
        assert_eq!(agree_articles("Walked into a alarm wire in the Burrow."),"Walked into an alarm wire in the Burrow.");
        assert_eq!(agree_articles("Made an pit safe."),"Made a pit safe.");
        assert_eq!(agree_articles("A eel and a unicorn and an hour and a one-off"),"An eel and a unicorn and an hour and a one-off");
    }

    #[test]
    fn a_figure_sets_its_thousands_apart() {
        let said:Vec<String>=[0,999,1000,1203,-4500,1_000_000].into_iter().map(super::grouped).collect();
        assert_eq!(said,["0","999","1,000","1,203","-4,500","1,000,000"]);
    }

    #[test]
    fn a_figure_takes_the_article_of_how_it_is_said() {
        assert_eq!(agree_articles("a 18-year-old, a 11 col bounty, a 80 col bounty, a 800 col bounty"),"an 18-year-old, an 11 col bounty, an 80 col bounty, an 800 col bounty");
        assert_eq!(agree_articles("an 3 col purse, an 110 col purse"),"a 3 col purse, a 110 col purse");
    }

    #[test]
    fn a_literal_that_ends_in_an_article_agrees_with_the_noun_filled_in_after_it() {
        assert_eq!(super::agree_trailing("Walked into a ","alarm wire"),"Walked into an ");
        assert_eq!(super::agree_trailing("a ","pit"),"a ");
        assert_eq!(super::agree_trailing("Walked into the ","alarm wire"),"Walked into the ");
        assert_eq!(super::agree_trailing("Took data ","alarm wire"),"Took data ");
    }

    #[test]
    fn words_that_merely_contain_an_article_are_left_alone() {
        let text="Alarm wires and an oath; banana, a, then nothing. Plan A";
        assert_eq!(agree_articles(text),text);
    }
}

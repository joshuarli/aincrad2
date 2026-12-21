//! The ring of what a person takes one other to know. It only keeps and lets go; who is
//! presumed to know what, and why, is the world's to decide.
use a2_protocol::Presumed;

/// Takes `entry` into `ring`, which is held ascending by what each entry is of. The same thing
/// presumed again replaces the earlier entry at the new value and time. A ring over `limit` lets
/// go of the entry with the oldest time first, the lower key among equals, which may be the one
/// arriving. A limit of zero keeps nothing.
pub fn presume(ring:&mut Vec<Presumed>,entry:Presumed,limit:usize) {
    if limit==0 {ring.clear();return;}
    let key=entry.key();
    match ring.binary_search_by_key(&key,Presumed::key) {
        Ok(at)=>{ring[at]=entry;}
        Err(insert_at)=>{
            if ring.len()==limit {
                // `ring` is ascending by key, so the earliest entry with minimum `when` also has the lowest key.
                let oldest=ring.iter().enumerate().min_by_key(|(_,held)|held.when).map(|(at,_)|at).expect("a full ring holds something");
                if (entry.when,key)<=(ring[oldest].when,ring[oldest].key()) {return;}
                ring[oldest]=entry;
                if insert_at<=oldest {ring[insert_at..=oldest].rotate_right(1);} else {ring[oldest..insert_at].rotate_left(1);}
                return;
            }
            let mut evicted=false;
            while ring.len()>=limit {
                let oldest=ring.iter().enumerate().min_by_key(|(_,held)|held.when).map(|(at,_)|at).expect("a full ring holds something");
                if (entry.when,key)<=(ring[oldest].when,ring[oldest].key()) {return;}
                ring.remove(oldest);
                evicted=true;
            }
            let at=if evicted {ring.binary_search_by_key(&key,Presumed::key).expect_err("the entry is not held")} else {insert_at};
            if ring.len()==ring.capacity() {ring.reserve_exact(1);}
            ring.insert(at,entry);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::SimTime;
    use a2_base::ids::FactKindId;
    use a2_protocol::{FactRef,PresumedWhat};

    fn fact(a:u32,value:i32,when:u32)->Presumed {Presumed {what:PresumedWhat::Fact {fact:FactRef {kind:FactKindId(0),a,b:0},value},when:SimTime(when)}}
    fn held(ring:&[Presumed])->Vec<u32> {ring.iter().map(|entry|match &entry.what {PresumedWhat::Fact {fact,..}=>fact.a,PresumedWhat::Incident {..}=>unreachable!()}).collect()}

    #[test]
    fn the_oldest_goes_first_and_ties_go_by_key() {
        let mut ring=Vec::new();
        for entry in [fact(5,0,30),fact(2,0,10),fact(9,0,10),fact(1,0,20)] {presume(&mut ring,entry,4);}
        assert_eq!(held(&ring),[1,2,5,9],"kept ascending by key");
        presume(&mut ring,fact(7,0,40),4);
        assert_eq!(held(&ring),[1,5,7,9],"of the two oldest, the lower key goes");
        presume(&mut ring,fact(3,0,50),4);
        assert_eq!(held(&ring),[1,3,5,7],"then the other of the two oldest");
        presume(&mut ring,fact(0,0,5),4);
        assert_eq!(held(&ring),[1,3,5,7],"an arrival that is itself the oldest is the one let go");
    }

    #[test]
    fn presuming_the_same_thing_again_renews_it_and_zero_keeps_nothing() {
        let mut ring=Vec::new();
        presume(&mut ring,fact(1,5,10),2);presume(&mut ring,fact(2,5,20),2);presume(&mut ring,fact(1,9,30),2);
        assert_eq!(ring,[fact(1,9,30),fact(2,5,20)]);
        presume(&mut ring,fact(3,0,40),2);
        assert_eq!(held(&ring),[1,3],"the renewed entry outlasts the one that was older");
        presume(&mut ring,fact(4,0,50),0);assert!(ring.is_empty());
    }

    #[test]
    fn presume_matches_reference_across_randomized_sequences() {
        let mut rng=a2_base::rng::Pcg32::new(0x5052_4553_554d_4501,1);
        for case in 0..200 {
            let limit=usize::try_from(rng.range(0,17)).unwrap();
            let mut fast=Vec::new();
            let mut reference:Vec<Presumed>=Vec::new();
            for _ in 0..48 {
                let entry=fact(rng.range(0,24),rng.range(0,10) as i32,rng.range(0,12)*10);
                presume(&mut fast,entry.clone(),limit);
                if limit==0 {
                    reference.clear();
                } else if let Some(at)=reference.iter().position(|h|h.key()==entry.key()) {
                    reference[at]=entry;
                } else {
                    reference.push(entry);
                    reference.sort_by_key(Presumed::key);
                    while reference.len()>limit {
                        let victim=reference.iter().enumerate().min_by_key(|(_,h)|(h.when,h.key())).map(|(i,_)|i).unwrap();
                        reference.remove(victim);
                    }
                }
                assert_eq!(fast,reference,"mismatch in case {case} limit={limit}");
            }
        }
    }
}

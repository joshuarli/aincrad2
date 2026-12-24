//! How a continuation of a saved run may differ from the run: its tuning and its profile.
//! A profile is what the pack's tuning says of settling, so a checkpoint carries its own and
//! no name has to be trusted. A continuation under another one is a fork and must say so.
use super::*;

/// Every routine day decided in full. This one setting tells the profiles apart.
const REFERENCE_SETTLING:u16=0;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Profile {Production,Reference,Selective,Accelerated}
impl Profile {
    pub(super) fn of(content:&Content)->Self {
        match content.tuning.settle_full_every {REFERENCE_SETTLING=>Self::Reference,a2_sim::SELECTIVE_SETTLING=>Self::Selective,a2_sim::ACCELERATED_SETTLING.. =>Self::Accelerated,_=>Self::Production}
    }
    pub(super) const fn name(self)->&'static str {match self {Self::Production=>"production",Self::Reference=>"reference",Self::Selective=>"selective",Self::Accelerated=>"accelerated"}}
    /// How a pack of the profile settles, where the profile alone says it.
    const fn settling(self)->Option<u16> {match self {Self::Production=>None,Self::Reference=>Some(REFERENCE_SETTLING),Self::Selective=>Some(a2_sim::SELECTIVE_SETTLING),Self::Accelerated=>Some(a2_sim::ACCELERATED_SETTLING)}}
}
impl std::str::FromStr for Profile {
    type Err=String;
    fn from_str(given:&str)->std::result::Result<Self,String> {
        match given {"production"=>Ok(Self::Production),"reference"=>Ok(Self::Reference),"selective"=>Ok(Self::Selective),"accelerated"=>Ok(Self::Accelerated),_=>Err("a continuation's profile is production, reference, selective or accelerated".into())}
    }
}

/// What `time-from` and `diagnose-from` were asked to change.
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub(super) struct Fork {pub tuning:Option<PathBuf>,pub profile:Option<Profile>,pub explicit:bool}
/// The settling a continuation runs with and the one its checkpoint was made with.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct Settling {pub profile:Profile,pub full_every:u16,pub saved:Profile,pub saved_full_every:u16}
impl Settling {
    pub(super) fn line(&self)->String {
        let now=format!("profile {} (settle-full-every {})",self.profile.name(),self.full_every);
        if self.full_every==self.saved_full_every {now} else {format!("{now}, forked from {} (settle-full-every {})",self.saved.name(),self.saved_full_every)}
    }
}
impl Fork {
    /// Gives a restored world the asked tuning and profile, or refuses to change its settling unasked.
    pub(super) fn apply(&self,world:&mut World)->Result<Settling> {
        let (saved,saved_full_every)=(Profile::of(&world.content),world.content.tuning.settle_full_every);
        if let Some(dir)=&self.tuning {graft_tuning(world,dir)?;}
        if let Some(asked)=self.profile&&asked!=Profile::of(&world.content)&&let Some(every)=asked.settling() {
            Arc::make_mut(&mut world.content).tuning.settle_full_every=every;
            world.content_fp=world.content.fingerprint();
        }
        let (profile,full_every)=(Profile::of(&world.content),world.content.tuning.settle_full_every);
        if let Some(asked)=self.profile&&asked!=profile {
            return Err(format!("the checkpoint is a {} run and its tuning says nothing of how a {} one settles; take that from a pack with --tuning DIR",saved.name(),asked.name()).into());
        }
        if full_every!=saved_full_every&&!self.explicit {
            return Err(format!("the checkpoint is a {} run (settle-full-every {saved_full_every}) and would go on as {} (settle-full-every {full_every}); add --fork to mean it, or --profile {} to keep it",saved.name(),profile.name(),saved.name()).into());
        }
        Ok(Settling {profile,full_every,saved,saved_full_every})
    }
}

#[cfg(all(test,feature="authoring"))]
mod tests {
    use super::*;
    fn world(settle_full_every:u16)->World {
        let mut content=test_support::content().clone();content.tuning.settle_full_every=settle_full_every;
        World::new_shared(Arc::new(content),Arc::clone(&super::super::tests::battle_rules().pack),1)
    }
    fn shipped()->PathBuf {Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")}
    #[test]
    fn a_checkpoint_keeps_its_profile_unless_the_fork_is_explicit() {
        let shipped_every=test_support::content().tuning.settle_full_every;assert_ne!(shipped_every,REFERENCE_SETTLING);
        // Naming the profile a run has, or none, changes nothing of it.
        for (every,profile) in [(shipped_every,Profile::Production),(REFERENCE_SETTLING,Profile::Reference),(a2_sim::SELECTIVE_SETTLING,Profile::Selective),(a2_sim::ACCELERATED_SETTLING,Profile::Accelerated)] {for named in [None,Some(profile)] {
            let mut same=world(every);let before=same.hash();
            let settling=Fork {profile:named,..Fork::default()}.apply(&mut same).unwrap();
            assert_eq!((same.hash(),settling.profile,settling.full_every),(before,profile,every));
        }}
        // A production run goes on as a reference one only when the fork is asked for.
        let refused=Fork {profile:Some(Profile::Reference),..Fork::default()}.apply(&mut world(shipped_every)).unwrap_err().to_string();
        assert!(refused.contains("--fork"),"{refused}");
        let mut forked=world(shipped_every);
        let settling=Fork {profile:Some(Profile::Reference),explicit:true,..Fork::default()}.apply(&mut forked).unwrap();
        assert_eq!((settling.profile,settling.saved,forked.content.tuning.settle_full_every),(Profile::Reference,Profile::Production,REFERENCE_SETTLING));
        assert_eq!(forked.content_fp,forked.content.fingerprint());forked.validate_invariants().unwrap();
        let mut cheap=world(REFERENCE_SETTLING);
        let settling=Fork {profile:Some(Profile::Accelerated),explicit:true,..Fork::default()}.apply(&mut cheap).unwrap();
        assert_eq!((settling.profile,settling.saved,settling.full_every),(Profile::Accelerated,Profile::Reference,a2_sim::ACCELERATED_SETTLING));
        // The shipped tuning would quietly make a reference run settle.
        let tuning=Some(shipped());
        let refused=Fork {tuning:tuning.clone(),..Fork::default()}.apply(&mut world(REFERENCE_SETTLING)).unwrap_err().to_string();
        assert!(refused.contains("--profile reference"),"{refused}");
        let kept=Fork {tuning:tuning.clone(),profile:Some(Profile::Reference),explicit:false}.apply(&mut world(REFERENCE_SETTLING)).unwrap();
        assert_eq!((kept.profile,kept.full_every),(Profile::Reference,REFERENCE_SETTLING));
        let forked=Fork {tuning,profile:Some(Profile::Production),explicit:true}.apply(&mut world(REFERENCE_SETTLING)).unwrap();
        assert_eq!((forked.profile,forked.full_every),(Profile::Production,shipped_every));
        // Nothing in a reference run says how a production one settles.
        assert!(Fork {profile:Some(Profile::Production),explicit:true,..Fork::default()}.apply(&mut world(REFERENCE_SETTLING)).unwrap_err().to_string().contains("--tuning"));
    }
    #[test]
    fn both_continuations_take_the_fork_from_the_command_line() {
        let wanted=Fork {tuning:Some("candidate".into()),profile:Some(Profile::Reference),explicit:true};
        for command in ["time-from","diagnose-from"] {
            match parse([command,"saved","latest","2","--tuning","candidate","--profile","reference","--fork"].map(OsString::from)).unwrap() {
                Parsed::Command(Cmd::TimeFrom {day:None,fork,..}|Cmd::DiagnoseFrom {checkpoint:continuation::Checkpoint::Latest,fork,..})=>assert_eq!(fork,wanted),
                _=>panic!("wrong command"),
            }
            assert!(parse([command,"saved","1","2","--profile","exercise"].map(OsString::from)).is_err());
        }
    }
}

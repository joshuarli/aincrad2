//! Compile the bounded rules for invitations, shared episodes and standing bonds.
use super::*;

const RULES:&[Field]=&[
    req("date-minutes",W),
    req("wedding-minutes",W),
    req("intimacy-minutes",W),
    req("reconcile-minutes",W),
    req("care-minutes",W),
    req("care-eases",W),
    req("care-recovers",W),
    req("faithfulness",W),
    req("affair-interest",W),
    req("accusation-confidence",W),
    req("grief-strain",W),
    req("guilt-strain",W),
    req("date-affinity",W),
    req("marriage-affinity",W),
    req("marriage-trust",W),
    req("intimacy-affinity",W),
    req("company-affinity",W),
    req("company-trust",W),
    req("betrayal-trust",W),
    req("separation-trust",W),
    req("forgive-trust",W),
    req("recovery-trust",W),
    req("familiarity",W),
    req("dates-before-marriage",W),
    req("evidence-cap",W),
    req("courtship-cap",W),
    req("invitation-days",W),
    req("cooldown-days",W),
    req("date-cost",W),
    req("wedding-cost",W),
];
pub(super) fn shape(category:&str)->Option<&'static [Field]> {if category=="relationships" {Some(RULES)} else {None}}
pub(super) fn compile(d:&Decl,pack:&mut Content)->Result<()> {
    pack.relationships=RelationshipRules {
        date_minutes:d.whole("date-minutes")?,
        wedding_minutes:d.whole("wedding-minutes")?,
        intimacy_minutes:d.whole("intimacy-minutes")?,
        reconcile_minutes:d.whole("reconcile-minutes")?,
        care_minutes:d.whole("care-minutes")?,
        care_eases:d.whole("care-eases")?,
        care_recovers:d.whole("care-recovers")?,
        faithfulness:d.whole("faithfulness")?,
        affair_interest:d.whole("affair-interest")?,
        accusation_confidence:d.whole("accusation-confidence")?,
        grief_strain:d.whole("grief-strain")?,
        guilt_strain:d.whole("guilt-strain")?,
        date_affinity:d.whole("date-affinity")?,
        marriage_affinity:d.whole("marriage-affinity")?,
        marriage_trust:d.whole("marriage-trust")?,
        intimacy_affinity:d.whole("intimacy-affinity")?,
        company_affinity:d.whole("company-affinity")?,
        company_trust:d.whole("company-trust")?,
        betrayal_trust:d.whole("betrayal-trust")?,
        separation_trust:d.whole("separation-trust")?,
        forgive_trust:d.whole("forgive-trust")?,
        recovery_trust:d.whole("recovery-trust")?,
        familiarity:d.whole("familiarity")?,
        dates_before_marriage:d.whole("dates-before-marriage")?,
        evidence_cap:d.whole("evidence-cap")?,
        courtship_cap:d.whole("courtship-cap")?,
        invitation_days:d.whole("invitation-days")?,
        cooldown_days:d.whole("cooldown-days")?,
        date_cost:d.whole("date-cost")?,
        wedding_cost:d.whole("wedding-cost")?,
    };
    Ok(())
}
pub(super) fn validate(nodes:&[SourceNode],pack:&Content)->Result<()> {
    let authored:Vec<_>=nodes.iter().filter(|source|source.category()=="relationships").collect();
    if authored.len()>1 {return Err(Error::new("exactly one relationships block is allowed"));}
    let Some(source)=authored.first() else {
        if pack.verbs.iter().any(|verb|matches!(verb.resolver.as_str(),"relationship"|"care-for-spouse"|"separate"|"tell-affair"|"accuse-affair"|"answer-accusation"|"forgive-incident")) {return Err(Error::new("relationship verbs require a relationships block"));}
        return Ok(());
    };
    let rules=&pack.relationships;
    if [rules.date_minutes,rules.wedding_minutes,rules.intimacy_minutes,rules.reconcile_minutes,rules.care_minutes].contains(&0) {return Err(source.error("relationship episode durations must be positive"));}
    if [rules.evidence_cap,rules.courtship_cap,rules.invitation_days,rules.cooldown_days,rules.dates_before_marriage].contains(&0) {return Err(source.error("relationship bounds and invitation lifetimes must be positive"));}
    if [rules.date_cost,rules.wedding_cost].into_iter().any(|amount|amount>i32::MAX as u32) {return Err(source.error("relationship expenses must fit a signed controller outcome"));}
    if [rules.familiarity,rules.faithfulness,rules.affair_interest,rules.accusation_confidence,rules.care_eases,rules.care_recovers,rules.grief_strain,rules.guilt_strain].into_iter().any(|value|value>1000) {return Err(source.error("relationship chances, confidence and strain must be within 0..1000"));}
    if [rules.date_affinity,rules.marriage_affinity,rules.marriage_trust,rules.intimacy_affinity,rules.company_affinity,rules.company_trust,rules.betrayal_trust,rules.separation_trust,rules.forgive_trust,rules.recovery_trust].into_iter().any(|value|value.unsigned_abs()>1000) {return Err(source.error("relationship affinity and trust must be within -1000..1000"));}
    Ok(())
}

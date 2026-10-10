use a2_base::fixed::{mul_div,mul_div_wide_u64};

/// Integer Gini on a 0–1000 scale for at most u16::MAX wallets.
/// An empty or all-zero population has no inequality.
pub fn gini_permille(values: &[u32]) -> u16 {
    assert!(values.len()<=usize::from(u16::MAX),"population exceeds the birth domain");
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let sum: i64 = sorted.iter().map(|value| i64::from(*value)).sum();
    if sorted.is_empty() || sum == 0 { return 0; }
    let n = i64::try_from(sorted.len()).expect("population length fits i64");
    let weighted: i64 = sorted.iter().enumerate()
        .map(|(index, value)| (2 * i64::try_from(index).expect("index fits i64") + 1 - n) * i64::from(*value))
        .sum();
    // n <= 65535 and sum <= n * u32::MAX, so n * sum < 2^64.
    // A nonempty population with positive wealth makes the divisor positive.
    let divisor=u64::try_from(n).expect("population is positive")*u64::try_from(sum).expect("wealth is positive");
    u16::try_from(mul_div_wide_u64(weighted,1000,divisor)).expect("Gini is in 0..=1000")
}

pub fn median(values: &[i64]) -> Option<i64> {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let middle=usize::try_from(mul_div(i64::try_from(sorted.len()).expect("length fits i64"),1,2)).expect("median index fits");
    if sorted.is_empty(){return None;}
    if sorted.len().is_multiple_of(2) {
        // Halve before adding so two extreme values cannot overflow their mean.
        let a=sorted[middle-1];let b=sorted[middle];
        Some(mul_div(a,1,2)+mul_div(b,1,2)+i64::from(a.rem_euclid(2)+b.rem_euclid(2)>=2))
    }else{Some(sorted[middle])}
}

pub fn percentile(values: &[u32], percentage: u16) -> Option<u32> {
    assert!(percentage <= 100, "percentile must be in 0..=100");
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    if sorted.is_empty() { return None; }
    let last=i64::try_from(sorted.len()-1).expect("length fits i64");
    let whole=mul_div(last,1,100);
    let index=whole*i64::from(percentage)+mul_div(last.rem_euclid(100),i64::from(percentage),100);
    Some(sorted[usize::try_from(index).expect("percentile index fits usize")])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inequality_handles_equality_poverty_and_single_wealth_holder() {
        assert_eq!(gini_permille(&[]), 0);
        assert_eq!(gini_permille(&[0, 0]), 0);
        assert_eq!(gini_permille(&[10, 10, 10]), 0);
        assert_eq!(gini_permille(&[0, 0, 30]), 666);
    }
    #[test]
    fn medians_floor_negative_halfway_values() {
        assert_eq!(median(&[]), None);
        assert_eq!(median(&[-2, -1]), Some(-2));
        assert_eq!(median(&[3, 8, 2]), Some(3));
    }
}

pub fn histogram_median(counts: &std::collections::BTreeMap<u32,u64>) -> Option<u32> {
    let total:u64=counts.values().copied().sum();
    if total==0{return None;}
    let low_rank=u64::try_from(mul_div(i64::try_from(total-1).expect("histogram count fits"),1,2)).expect("rank fits");
    let high_rank=u64::try_from(mul_div(i64::try_from(total).expect("histogram count fits"),1,2)).expect("rank fits");
    let mut cumulative=0;let mut low=None;
    for (&duration,&count) in counts {
        cumulative+=count;
        if cumulative>low_rank&&low.is_none(){low=Some(duration);}
        if cumulative>high_rank{return Some(u32::try_from(mul_div(i64::from(low.expect("lower rank reached"))+i64::from(duration),1,2)).expect("median duration fits"));}
    }
    unreachable!("histogram total includes every bucket")
}

#[cfg(test)]
mod histogram_tests {
    use super::*;
    #[test]
    fn histogram_median_counts_frequency_without_expanding_observations() {
        let counts=std::collections::BTreeMap::from([(10,3),(40,1)]);
        assert_eq!(histogram_median(&counts),Some(10));
        assert_eq!(histogram_median(&std::collections::BTreeMap::from([(10,1),(41,1)])),Some(25));
        assert_eq!(histogram_median(&std::collections::BTreeMap::from([(10,0)])),None);
    }
}

#[cfg(test)]
mod gini_population_tests {
    use super::gini_permille;
    #[test]
    fn inequality_keeps_full_wallets_at_roadmap_and_birth_population_sizes() {
        let mut values=vec![0;10_000];values[5_000..].fill(u32::MAX);
        assert_eq!(gini_permille(&values),500);
        let mut values=vec![u32::MAX;usize::from(u16::MAX)];
        assert_eq!(gini_permille(&values),0);
        values[..16_383].fill(0);
        assert_eq!(gini_permille(&values),249);
        values[..32_767].fill(0);
        assert_eq!(gini_permille(&values),499);
    }
    #[test]
    #[should_panic(expected="population exceeds")]
    fn inequality_rejects_a_roster_larger_than_the_birth_domain() {
        gini_permille(&vec![0;usize::from(u16::MAX)+1]);
    }
}

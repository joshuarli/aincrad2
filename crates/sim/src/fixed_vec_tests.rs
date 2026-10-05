use a2_base::FixedVec;

#[test]
fn bounded_sequences_preserve_postcard_bytes_and_reject_excess_elements() {
    let values:FixedVec<u32,3>=[1,128,65536].into();
    let bytes=postcard::to_allocvec(&values).unwrap();
    assert_eq!(bytes,postcard::to_allocvec(&vec![1u32,128,65536]).unwrap());
    assert_eq!(postcard::from_bytes::<FixedVec<u32,3>>(&bytes).unwrap(),values);
    let excess=postcard::to_allocvec(&vec![1u32,2,3,4]).unwrap();
    assert!(postcard::from_bytes::<FixedVec<u32,3>>(&excess).is_err());
}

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

#[test]
fn every_domain_capacity_has_the_same_wire_sequence_and_rejects_overflow() {
    fn boundary<const N:usize>() {
        let items:Vec<u32>=(0..u32::try_from(N).unwrap()).collect();
        let values=FixedVec::<_,N>::try_from(items.clone()).unwrap();
        let bytes=postcard::to_allocvec(&items).unwrap();
        assert_eq!(postcard::to_allocvec(&values).unwrap(),bytes);
        assert_eq!(postcard::from_bytes::<FixedVec<u32,N>>(&bytes).unwrap(),values);
        let mut excess=items;excess.push(u32::try_from(N).unwrap());
        assert!(postcard::from_bytes::<FixedVec<u32,N>>(&postcard::to_allocvec(&excess).unwrap()).is_err());
    }
    boundary::<0>();boundary::<3>();boundary::<4>();boundary::<6>();boundary::<7>();
    boundary::<8>();boundary::<16>();boundary::<32>();boundary::<47>();
    boundary::<48>();boundary::<49>();boundary::<63>();boundary::<64>();
}

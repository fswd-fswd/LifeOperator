use super::*;

// Rebuild the least set by a deliberately different, unindexed algorithm.
fn recompute(roots: &[Option<Fact>]) -> BTreeSet<Fact> {
    let mut set: BTreeSet<_> = roots.iter().flatten().copied().collect();
    loop {
        let mut next = set.clone();
        for &Fact(x, p, y) in &set {
            for &Fact(b, q, z) in &set {
                if y != b {
                    continue;
                }
                for &Fact(l, k, r) in &set {
                    if l == p && k == q {
                        next.insert(Fact(x, r, z));
                    }
                }
            }
        }
        if next == set {
            return set;
        }
        set = next;
    }
}

#[test]
fn replacements_cycles_and_duplicate_roots_match_least_closure() {
    let mut field = Field::default();
    let mut slots = [None; 10];
    let mut seed = 17_u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as i64
    };
    let mut old = BTreeSet::new();
    for i in 0..2048 {
        let slot = (next() % 10) as usize;
        let (x, p, y) = (next() % 4, next() % 4, next() % 4);
        let deleting = next() % 3 == 0;
        slots[slot] = (!deleting).then_some(Fact(x, p, y));
        let pairs = if deleting {
            Relation::default()
        } else {
            Relation::pair(x, y)
        };
        let (diff, _) = field
            .replace(
                UnitId((slot % 2) as u32),
                (slot / 2) as i64,
                Claim { label: p, pairs },
                |d| Ok(d.clone()),
            )
            .unwrap();
        let expected = recompute(&slots);
        assert_eq!(
            old.symmetric_difference(&expected)
                .copied()
                .collect::<BTreeSet<_>>(),
            diff,
            "edit {i}"
        );
        for a in 0..4 {
            for b in 0..4 {
                for c in 0..4 {
                    let f = Fact(a, b, c);
                    assert_eq!(
                        field.index.contains(f),
                        expected.contains(&f),
                        "edit {i} {f:?}"
                    );
                }
            }
        }
        old = expected;
    }
}

#[test]
fn fanout_overflow_keeps_the_previous_sources_and_indices() {
    let mut f = Field::default();
    let left =
        Relation::try_from((0..33).map(|n| (100 + n, 500)).collect::<BTreeSet<_>>()).unwrap();
    let right =
        Relation::try_from((0..33).map(|n| (500, 600 + n)).collect::<BTreeSet<_>>()).unwrap();
    let mut write =
        |slot, label, pairs| f.replace(UnitId(1), slot, Claim { label, pairs }, |_| Ok(()));
    write(1, 1, left).unwrap();
    write(2, 2, right).unwrap();
    write(3, 2, Relation::pair(999, 4)).unwrap();
    assert!(matches!(
        write(3, 2, Relation::pair(1, 3)),
        Err(LoError::QuotaExceeded { .. })
    ));
    assert!(f.index.contains(Fact(999, 2, 4)));
    assert!(!f.index.contains(Fact(1, 2, 3)));
    assert!(f.index.row(FieldAxis::Label, 3).is_empty());
    assert_eq!(f.size, 67);
}

#[test]
fn irrelevant_components_do_not_enter_the_derivation_queue() {
    let mut f = Field::default();
    let many = Relation::try_from((100..900).map(|x| (x, x + 1)).collect::<BTreeSet<_>>()).unwrap();
    f.replace(
        UnitId(1),
        0,
        Claim {
            label: 10,
            pairs: many,
        },
        |_| Ok(()),
    )
    .unwrap();
    let (_, work) = f
        .replace(
            UnitId(1),
            1,
            Claim {
                label: 99,
                pairs: Relation::pair(5, 6),
            },
            |_| Ok(()),
        )
        .unwrap();
    assert_eq!(work, 2); // one root pair, one activation, no successful join.
}

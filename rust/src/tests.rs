use super::*;
use model::parse_moves;

fn check<const N: usize>(scramble: &str) {
    let moves = parse_moves(scramble).unwrap();
    let cube = Stickers::<N>::solved().apply(&moves);
    let input: String = cube
        .0
        .iter()
        .map(|&x| b"URFDLB"[x as usize] as char)
        .collect();
    let search = Search(&AtomicBool::new(false));
    let solution = search.solve(&input, Stickers::<N>::SIDE as i64).unwrap();
    let output = solution
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        cube.apply(&parse_moves(&output).unwrap()).is_solved(),
        "{scramble} -> {output}"
    );
}

#[test]
fn three_by_three() {
    check::<54>("");
    check::<54>("R U F2 L' D2 R B U2 L' F D R2 U' F L2 B' D2 R' U2 F");
    check::<54>("U R2 F B R B2 R U2 L B2 R U' D' R2 F R' L B2 U2 F2");
}

#[test]
fn four_by_four() {
    check::<96>("");
    check::<96>("r");
    check::<96>("r U F2 l' D2 R B u2 L' f D R2 U' F l2 B' D2 r' U2 F");
    check::<96>("u' R U R' F R' F' R u");
    check::<96>("MR2 u' l MF B2 r2 b2 L2 u D R b u' ML F2 L r");
}

#[test]
fn booklet_notation() {
    assert_eq!(
        parse_moves("r f' l2 MR2").unwrap(),
        parse_moves("Rw Fw' Lw2 2R2").unwrap()
    );
    check::<96>("r2 B2 U2 l U2 r' U2 r U2 F2 r F2 l' B2 r2");
    check::<96>("MR2 U2 MR2 u2 MR2 u2 U2");
    check::<96>("r2 B2 U2 l U2 r' U2 r U2 F2 r F2 l' B2 r2 MR2 U2 MR2 u2 MR2 u2 U2 R U");
}

#[test]
fn accepts_swapped_blue_and_yellow() {
    let moves = parse_moves("MR2 u' l MF B2 r2 b2 L2 u D R b u' ML F2 L r").unwrap();
    let cube = Stickers::<96>::solved().apply(&moves);
    let input: String = cube
        .0
        .iter()
        .map(|&x| b"URFBLD"[x as usize] as char)
        .collect();
    let solution = Search(&AtomicBool::new(false)).solve(&input, 4).unwrap();
    assert!(cube.apply(&solution).is_solved());
}

#[test]
fn rejects_impossible_three_by_three_positions() {
    let mut cube = Stickers::<54>::solved();
    cube.0.swap(5, 10);
    assert_eq!(cube.validated_facelets(), Err(Error::FlippedEdge));
    let mut cube = Stickers::<54>::solved();
    cube.0.swap(10, 19);
    assert_eq!(cube.validated_facelets(), Err(Error::PermutationParity));
    let mut cube = Stickers::<54>::solved();
    cube.0.swap(8, 9);
    cube.0.swap(9, 20);
    assert_eq!(
        cube.validated_facelets(),
        Err(Error::Invalid("twisted-corner"))
    );
}

#[test]
fn short_scrambles_take_at_most_as_many_turns_to_solve() {
    for scramble in ["MR", "r U", "r U MR'", "r U2 f' ML"] {
        let turns = parse_moves(scramble).unwrap();
        let cube = Stickers::<96>::solved().apply(&turns);
        let solution = four::solve(cube, &Search(&AtomicBool::new(false))).unwrap();
        assert!(solution.len() <= turns.len(), "{scramble}");
        assert!(cube.apply(&solution).is_solved());
    }
}

#[test]
fn compact_turns_preserve_every_sticker() {
    // Give each sticker a distinct label so even swaps of like colours show up.
    let labelled = Stickers::<96>(std::array::from_fn(|i| i as u8));
    let turns = (0..54).map(Turn).filter(|m| m.face() % 3 == 0);
    for a in turns.clone() {
        for b in turns.clone() {
            for c in turns.clone() {
                let moves = [a, b, c];
                let short = shorten::compact(&moves);
                assert!(short.len() <= moves.len());
                assert_eq!(labelled.apply(&short), labelled.apply(&moves));
            }
        }
    }
    let moves = parse_moves("R L U F F' U' R' ML").unwrap();
    assert_eq!(shorten::compact(&moves), parse_moves("l").unwrap());
}

#[test]
fn joint_reduction_keeps_mixed_solutions_short() {
    let inputs = [
        "LDBULLBFURBUURBBRBUFBFUDLFDRFFLRLDDURBLUUDFDLLRDFUDRLBRDLDRFLFFDUBRBUUFFLLUFBBFDRRLFBURRBDLUBDRD",
        "BLRRULUUFFFLLBBDBBLFRDURLBFLURUDUDDLUUDUDRRBUDRFBLBRFRBBLLLBFLUBUFDFFLDBRURRLUDRDFFLUBFRDDBDRFFD",
        "DDRLFUFRRFDFLBLFURBDDLBUDLUDLURRDUURRBDFLBURRLDFDBFUBUDBFFRUULFBRLDBLRFBFRLDBRLFFUBBFBRUBLDUULDL",
    ];
    let search = Search(&AtomicBool::new(false));
    let mut total = 0;
    for input in inputs {
        total += search.solve(input, 4).unwrap().len();
    }
    assert!(total <= 50 * inputs.len(), "{total} moves");
}

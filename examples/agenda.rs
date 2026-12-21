// Tiny grounded, positive production engine, not a CLIPS emulator.
#[derive(Clone, Copy)]
struct Rule { needs: u8, adds: u8, priority: i8 }

fn run(rules: &[Rule], mut facts: u8) -> (u8, Vec<usize>) {
    let mut fired = vec![false; rules.len()];
    let mut trace = Vec::new();
    while let Some((i, rule)) = rules.iter().enumerate()
        .filter(|(i, rule)| !fired[*i] && facts & rule.needs == rule.needs)
        .min_by_key(|(i, rule)| (-i16::from(rule.priority), *i)) {
        fired[i] = true;
        trace.push(i);
        facts |= rule.adds;
    }
    (facts, trace)
}

fn least_model(rules: &[Rule], seed: u8, n: u32) -> u8 {
    let top = (1u8 << n) - 1;
    (0..=top).filter(|&state| state & seed == seed && rules.iter().all(|rule|
        state & rule.needs != rule.needs || state & rule.adds == rule.adds
    )).fold(top, |lhs, rhs| lhs & rhs)
}

fn main() {
    let rule = |needs, adds, priority| Rule { needs, adds, priority };
    let rules = [rule(1,2,0), rule(1,4,5), rule(6,8,0), rule(8,1,9)];
    assert_eq!(run(&rules, 1), (15, vec![1,0,2,3]));
    assert_eq!(run(&rules, 0), (0, vec![]));
    let mut count = 0;
    for a in 0..8 {
        for b in 0..8 {
            for c in 0..8 {
                let rules = [rule(a,1,0), rule(b,2,1), rule(c,4,-1)];
                let mut reversed = rules;
                reversed.reverse();
                for seed in 0..8 {
                    let (facts, mut trace) = run(&rules, seed);
                    assert_eq!(facts, least_model(&rules, seed, 3));
                    assert_eq!(facts, run(&reversed, seed).0);
                    let len = trace.len();
                    trace.sort_unstable();
                    trace.dedup();
                    assert_eq!(trace.len(), len);
                    count += 1;
                }
            }
        }
    }
    println!("agenda=1,0,2,3; closure fixtures={count}");
}

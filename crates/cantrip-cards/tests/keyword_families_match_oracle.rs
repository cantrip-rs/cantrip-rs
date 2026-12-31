//! Oracle text is a verification oracle, never the runtime classifier. Keyword factories must supply their typed tag.
use cantrip_api::*;
fn family(line:&str)->Option<KeywordFamily> {
    let line=line.trim_start();
    if line.starts_with("Cumulative upkeep") {Some(KeywordFamily::CumulativeUpkeep)}
    else if line.starts_with("Rampage") || line.starts_with("Trample; rampage") {Some(KeywordFamily::Rampage)}
    else if line.starts_with("Exploit") {Some(KeywordFamily::Exploit)}
    else if line.starts_with("Evolve") {Some(KeywordFamily::Evolve)}
    else if line.starts_with("Backup") {Some(KeywordFamily::Backup)} else {None}
}
#[test]
fn printed_triggered_keyword_families_are_tagged() {
    let table=CardTable::new(cantrip_cards::all());let mut wrong=Vec::new();let mut checked=0;
    for card in &table.cards {
        for kind in [KeywordFamily::CumulativeUpkeep, KeywordFamily::Rampage, KeywordFamily::Exploit, KeywordFamily::Evolve, KeywordFamily::Backup] {
            // One line may print backup more than once ("Backup 1, backup 1, backup 1"): each is an ability.
            let expected:usize=card.text.lines().filter(|l|family(l)==Some(kind)).map(|l|if kind==KeywordFamily::Backup {l.split('(').next().unwrap_or(l).split(", ").filter(|k|k.trim_start().to_ascii_lowercase().starts_with("backup")).count()} else {1}).sum();
            let got=card.abilities.iter().filter(|a|matches!(a,AbilityDef::Triggered(t) if t.keyword_family==Some(kind))).count();
            checked+=expected;if expected!=got {wrong.push(format!("{}: {kind:?} expected {expected}, tagged {got}",card.name));}
        }
    }
    assert!(checked>0);assert!(wrong.is_empty(),"{}",wrong.join("\n"));
}

/// Every printed "Bushido N" (CR 702.45a) is an ability of the card with that number of points, which is what counts "each
/// point of bushido it has" (Takeno, Samurai General); a counted X ("Bushido X, where X is ...", or the card saying of itself by name
/// that it "has bushido X, where X is ...": Fumiko the Lowblood) has some number.
#[test]
fn printed_bushido_abilities_have_their_number() {
    let table = CardTable::new(cantrip_cards::all());
    let state = GameState::new(2, 0);
    let mut wrong = Vec::new();
    let mut checked = 0;
    for card in &table.cards {
        // A reminder text names no ability, and what a card gives or a quoted ability has is not its own.
        let points_printed = |l: &'static str| l.trim_start().strip_prefix("Bushido ").or_else(|| l.split_once(" has bushido X, where X is ").filter(|(name, _)| card.name.starts_with(name)).map(|_| "X"));
        let printed: Vec<Option<u32>> = card.text.lines().filter_map(points_printed).map(|n| n.split(|c: char| !c.is_ascii_digit()).next().and_then(|n| n.parse().ok())).collect();
        let points: Vec<Option<fn(&GameState, ObjectId) -> u32>> = card.abilities.iter().filter_map(|a| if let AbilityDef::Triggered(t) = a { Some(t.bushido) } else { None }).filter(Option::is_some).collect();
        checked += printed.len();
        let agree = printed.len() == points.len() && printed.iter().zip(&points).all(|(n, f)| n.is_none_or(|n| f.is_some_and(|f| f(&state, ObjectId(0)) == n)));
        if !agree {
            wrong.push(format!("{}: prints {printed:?}, has {} bushido abilities", card.name, points.len()));
        }
    }
    assert!(checked > 0);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever you attack with two or more creatures with flying" (CR 508.1m, 603.2): one trigger for the declaration, counting
/// the creatures with flying among the ones it declared (CR 702.9). This creature may be one of them. A creature put onto the
/// battlefield attacking afterwards is not declared (CR 508.4), so it is not counted.
fn you_attack_with_two_fliers(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::AttackersDeclared { player, .. } = event else { return None };
    if *player != me.controller {
        return None;
    }
    let fliers = q.state().attackers.iter().filter(|a| q.chars(a.id).keywords.has(Keyword::Flying)).count();
    if fliers >= 2 { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, you_attack_with_two_fliers),
        |g, item| effects::draw(g, item, 1),
        "Whenever you attack with two or more creatures with flying, draw a card.",
    )],
    ..oracle::TIDE_SKIMMER
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever a creature with flying attacks" (CR 508.1m, 603.2): once for each attacker that has flying as it is declared,
/// whoever controls it.
fn a_creature_with_flying_attacks(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if targets::has_flying_creature(q, *attacker) => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ATTACKS, a_creature_with_flying_attacks),
        effects::may_draw_a_card,
        "Whenever a creature with flying attacks, you may draw a card.",
    )],
    ..oracle::WINDREADER_SPHINX
};

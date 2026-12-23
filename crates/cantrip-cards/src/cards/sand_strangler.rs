use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control, subtype_cards_in_graveyard, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "If you control a Desert or there is a Desert card in your graveyard" (CR 603.4), Desert read through the words of this
/// creature's text (CR 612.2).
fn a_desert_of_yours(q: &dyn Query, asker: &Asker) -> bool {
    let desert = q.words(asker.source).subtype(Subtype::Desert);
    permanents_with_subtype_you_control(q, asker.controller, desert) > 0 || subtype_cards_in_graveyard(q, asker.controller, desert) > 0
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::may_damage_first_target::<3>,
        "When this creature enters, if you control a Desert or there is a Desert card in your graveyard, you may have this creature deal 3 damage to target creature.",
    )
    .condition(a_desert_of_yours)
    .targets(&[targets::CREATURE])],
    ..oracle::SAND_STRANGLER
};

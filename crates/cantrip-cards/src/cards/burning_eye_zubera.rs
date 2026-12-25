use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "If 4 or more damage was dealt to it this turn": all the damage dealt to it this turn together, asked as it dies and again as the
/// ability resolves (CR 603.4).
fn four_or_more_damage_was_dealt_to_it(q: &dyn Query, asker: &Asker) -> bool {
    history::damage_dealt_to_this_turn(q.history(), asker.source) >= 4
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        effects::damage_first_target::<3>,
        "When this creature dies, if 4 or more damage was dealt to it this turn, this creature deals 3 damage to any target.",
    )
    .targets(&[targets::ANY])
    .condition(four_or_more_damage_was_dealt_to_it)],
    ..oracle::BURNING_EYE_ZUBERA
};

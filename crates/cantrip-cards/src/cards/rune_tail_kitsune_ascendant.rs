use cantrip_api::*;
use cantrip_mechanics::{effects, prevention};
use cantrip_oracle as oracle;

/// "When you have 30 or more life": a state trigger (CR 603.8).
fn you_have_30_or_more_life(q: &dyn Query, asker: &Asker) -> bool {
    q.state().player(asker.controller).life >= 30
}

/// Rune-Tail's Essence, the flipped half (CR 710.1b): a legendary enchantment.
pub static FLIPPED: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "Prevent all damage that would be dealt to creatures you control.",
        applies: prevention::damage_to_creatures_you_control,
        amount: PreventionAmount::All,
        then: None,
    }],
    ..oracle::RUNE_TAILS_ESSENCE
};

pub static CARD: CardDef = CardDef {
    abilities: &[state_triggered(you_have_30_or_more_life, effects::flip_self, "When you have 30 or more life, flip Rune-Tail.")],
    flip: Some(&FLIPPED),
    ..oracle::RUNE_TAIL_KITSUNE_ASCENDANT
};

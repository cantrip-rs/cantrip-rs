use cantrip_api::*;
use cantrip_mechanics::{effects, replacements, triggers};
use cantrip_oracle as oracle;

/// "If a spell or ability an opponent controls causes you to discard this card, put it onto the battlefield instead" (CR 614.1a): it is
/// still discarded, but never in the graveyard (the rulings).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::gain_life_amount::<4>,
        "When this creature enters, you gain 4 life.",
    )],
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        replacements::opponent_causes_discard_of_this,
        replacements::put_onto_the_battlefield_instead_apply,
        "put onto the battlefield instead of into the graveyard",
    )
    .own_everywhere()],
    ..oracle::OBSTINATE_BALOTH
};

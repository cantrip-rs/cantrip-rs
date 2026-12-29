use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Tap an untapped Wizard you control: Counter target spell unless its controller pays {1}." The Wizard tapped is a cost, not this
/// creature's own {T}, so one that came under its controller's control this turn counts, Patron Wizard itself among them (CR 302.6).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        tap_untapped(1, untapped_subtype_you_control::<{ lands::sub(Subtype::Wizard) }>),
        effects::counter_first_target_unless_pays::<1>,
        "Tap an untapped Wizard you control: Counter target spell unless its controller pays {1}.",
    )
    .targets(&[targets::SPELL])],
    ..oracle::PATRON_WIZARD
};

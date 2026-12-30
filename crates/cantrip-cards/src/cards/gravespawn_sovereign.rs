use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Tap five untapped Zombies you control" is a cost that taps permanents, not the {T} symbol, so Zombies that came under your
/// control this turn can be tapped, this one among them (CR 302.6, the ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        tap_untapped(5, untapped_subtype_you_control::<{ lands::sub(Subtype::Zombie) }>),
        effects::return_first_target_to_battlefield,
        "Tap five untapped Zombies you control: Put target creature card from a graveyard onto the battlefield under your control.",
    )
    .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD])],
    ..oracle::GRAVESPAWN_SOVEREIGN
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -3/-3 until end of turn." (CR 611.2a) is the instant's spell effect. The graveyard ability,
/// "{1}{B}, Exile this card from your graveyard: Put a +1/+1 counter on target creature you control. Activate only as a
/// sorcery." (CR 602.5d), is an activated ability of the card in the graveyard.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<-3, -3>),
    abilities: &[
        ability(cost("{1}{B}").and(EXILE_THIS), effects::plus_one_counters_on_target::<1>, "{1}{B}, Exile this card from your graveyard: Put a +1/+1 counter on target creature you control. Activate only as a sorcery.")
            .from(ZoneKind::Graveyard)
            .sorcery_speed()
            .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::WITHER_AND_BLOOM
};

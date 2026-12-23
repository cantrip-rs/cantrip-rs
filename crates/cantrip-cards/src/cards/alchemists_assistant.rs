use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Renew is an ability word (CR 207.2c): the ability is an ordinary activated ability of the card in the graveyard.
    abilities: &[ability(cost("{1}{B}").and(EXILE_THIS), effects::put_counters_on_target::<{ CounterKind::Lifelink as usize }, 1>, "Renew \u{2014} {1}{B}, Exile this card from your graveyard: Put a lifelink counter on target creature. Activate only as a sorcery.")
        .from(ZoneKind::Graveyard)
        .sorcery_speed()
        .targets(&[targets::CREATURE])],
    ..oracle::ALCHEMISTS_ASSISTANT
};

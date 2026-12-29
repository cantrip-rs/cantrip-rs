use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{2}{G}, Exile this card from your graveyard: Put two +1/+1 counters on target creature. Activate only as a sorcery."
/// (CR 602.5d, 122.1a): an activated ability of the card in the graveyard, sorcery speed only.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{G}").and(EXILE_THIS), effects::two_plus_one_counters_on_target, "{2}{G}, Exile this card from your graveyard: Put two +1/+1 counters on target creature. Activate only as a sorcery.")
            .from(ZoneKind::Graveyard)
            .sorcery_speed()
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::PLACID_ROTTENTAIL
};

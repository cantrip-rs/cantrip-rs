use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(exile_from_graveyard_of(1, |q, _, id| library::instant_or_sorcery_card(q, id))),
        effects::plus_one_counter_on_this,
        "{T}, Exile an instant or sorcery card from your graveyard: Put a +1/+1 counter on this creature.",
    )],
    ..oracle::TOME_SHREDDER
};

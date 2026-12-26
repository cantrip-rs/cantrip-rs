use cantrip_api::*;
use cantrip_mechanics::{fading, prevention, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(fading::enters::<4>),
    abilities: &[
        fading::upkeep("At the beginning of your upkeep, remove a fade counter from Defender en-Vec. If you can't, sacrifice it."),
        ability(remove_counters(CounterKind::Fade, 1), prevention::prevent_the_next_damage_to_first_target::<2>, "Remove a fade counter from this creature: Prevent the next 2 damage that would be dealt to any target this turn.")
            .targets(&[targets::ANY]),
    ],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 2 damage that would be dealt to any target this turn.")],
    ..oracle::DEFENDER_EN_VEC
};

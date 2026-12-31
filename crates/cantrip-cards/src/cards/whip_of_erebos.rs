use cantrip_api::*;
use cantrip_mechanics::{delayed, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::your_creatures, statics::have_lifelink, "Creatures you control have lifelink.")],
    abilities: &[ability(
        cost("{2}{B}{B}").and(TAP),
        delayed::return_first_target_with_haste_until_the_next_end_step,
        "{2}{B}{B}, {T}: Return target creature card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step. If it would leave the battlefield, exile it instead of putting it anywhere else. Activate only as a sorcery.",
    )
    .sorcery_speed()
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it.")],
    ..oracle::WHIP_OF_EREBOS
};

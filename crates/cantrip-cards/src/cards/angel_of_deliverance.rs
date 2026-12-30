use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers, you_have_delirium};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::this_deals_damage),
        effects::exile_targets,
        "Delirium \u{2014} Whenever this creature deals damage, if there are four or more card types among cards in your graveyard, exile target creature an opponent controls.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])
    .condition(you_have_delirium)],
    ..oracle::ANGEL_OF_DELIVERANCE
};

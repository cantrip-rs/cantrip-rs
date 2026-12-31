use cantrip_api::*;
use cantrip_mechanics::triggers::{THIS_DIES, THIS_ENTERS};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("ExileUndeadButler", "exile Undead Butler to return a creature card from your graveyard to your hand?", "Choose a creature card from your graveyard", "Exile it", "Don't");

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_mill::<3>, "When this creature enters, mill three cards."),
        triggered(
            THIS_DIES,
            |g, item| effects::may_exile_it_when_you_do(g, item, &CARD, &ASK),
            "When this creature dies, you may exile it. When you do, return target creature card from your graveyard to your hand.",
        ),
    ],
    delayed: &[delayed_trigger(effects::return_first_target_to_hand, "When you do, return target creature card from your graveyard to your hand.")
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::UNDEAD_BUTLER
};

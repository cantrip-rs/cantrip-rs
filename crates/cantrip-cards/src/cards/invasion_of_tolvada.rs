use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Target nonbattle permanent card from your graveyard" (CR 115.1, 110.4a).
fn nonbattle_permanent_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_card_in_your_graveyard(q, asker, t) && t.object().is_some_and(|card| !q.chars(card).is(CardType::Battle))
}

pub static BACK: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, statics::your_creature_tokens, statics::have_lifelink, "Creature tokens you control get +1/+0 and have lifelink."),
        static_ability(Layer::PtModify, statics::your_creature_tokens, statics::plus_pt::<1, 0>, "Creature tokens you control get +1/+0 and have lifelink.").continues(),
    ],
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        |g, item| tokens::create(g, item.controller, &tokens::WHITE_BLACK_FLYING_SPIRIT, 1).map(|_| ()),
        "At the beginning of your end step, create a 1/1 white and black Spirit creature token with flying.",
    )],
    ..oracle::THE_BROKEN_SKY
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::return_first_target_to_battlefield,
        "When this Siege enters, return target nonbattle permanent card from your graveyard to the battlefield.",
    )
    .targets(&[target(nonbattle_permanent_card_in_your_graveyard)])],
    back: Some(&BACK),
    ..oracle::INVASION_OF_TOLVADA
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_BLACK_FLYING_SPIRIT];

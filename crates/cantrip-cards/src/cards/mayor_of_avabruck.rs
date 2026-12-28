use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens, triggers, werewolves};
use cantrip_oracle as oracle;

/// "Each other creature you control that's a Werewolf or a Wolf" (CR 613.4c): one that is both gets the bonus once.
fn other_werewolf_and_wolf_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && statics::other_wolves_and_werewolves_you_control(q, source, affected, so_far)
}

pub static BACK: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        other_werewolf_and_wolf_creatures,
        statics::plus_pt::<1, 1>,
        "Each other creature you control that's a Werewolf or a Wolf gets +1/+1.",
    )],
    abilities: &[
        triggered(triggers::YOUR_END_STEP, tokens::create_a_wolf, "At the beginning of your end step, create a 2/2 green Wolf creature token."),
        werewolves::TRANSFORM_AFTER_TWO_SPELLS,
    ],
    ..oracle::HOWLPACK_ALPHA
};

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Human) }>,
        statics::plus_pt::<1, 1>,
        "Other Human creatures you control get +1/+1.",
    )],
    abilities: &[werewolves::TRANSFORM_AFTER_NO_SPELLS],
    back: Some(&BACK),
    ..oracle::MAYOR_OF_AVABRUCK
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];

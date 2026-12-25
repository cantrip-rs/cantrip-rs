use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS_OR_ATTACKS, effects::venture_into_the_dungeon, "Whenever Nadaar enters or attacks, venture into the dungeon.")],
    statics: &[static_ability(
        Layer::PtModify,
        |q, source, affected, so_far| statics::you_have_completed_a_dungeon(q, source) && statics::other_creatures_you_control(q, source, affected, so_far),
        statics::plus_pt::<1, 1>,
        "Other creatures you control get +1/+1 as long as you've completed a dungeon.",
    )],
    ..oracle::NADAAR_SELFLESS_PALADIN
};

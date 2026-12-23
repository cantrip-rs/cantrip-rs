use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

fn itself_with_a_completed_dungeon(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && statics::you_have_completed_a_dungeon(q, source)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::venture_into_the_dungeon, "When this creature enters, venture into the dungeon.")],
    statics: &[
        static_ability(Layer::Ability, itself_with_a_completed_dungeon, statics::have_flying, "As long as you've completed a dungeon, this creature gets +3/+0 and has flying."),
        static_ability(Layer::PtModify, itself_with_a_completed_dungeon, statics::plus_pt::<3, 0>, "As long as you've completed a dungeon, this creature gets +3/+0 and has flying.").continues(),
    ],
    ..oracle::CLOISTER_GARGOYLE
};

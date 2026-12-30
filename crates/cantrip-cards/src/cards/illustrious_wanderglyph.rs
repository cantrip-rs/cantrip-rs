use cantrip_api::*;
use cantrip_mechanics::{statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Other artifact creatures you control get +2/+2 as long as you have the city's blessing" (CR 702.131c, 613.4c).
fn other_artifact_creatures_with_the_citys_blessing(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().player(q.controller(source)).citys_blessing && statics::other_artifact_creatures_you_control(q, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    ascend: true,
    abilities: &[triggered(
        triggers::EACH_UPKEEP,
        tokens::create_gnomes::<1>,
        "At the beginning of each upkeep, create a 1/1 colorless Gnome artifact creature token.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        other_artifact_creatures_with_the_citys_blessing,
        statics::plus_pt::<2, 2>,
        "Other artifact creatures you control get +2/+2 as long as you have the city's blessing.",
    )],
    ..oracle::ILLUSTRIOUS_WANDERGLYPH
};

pub static EXTRA: &[&CardDef] = &[&tokens::GNOME];

use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Lieutenant — As long as you control your commander, this creature gets +2/+2" (CR 903.3d, 613.4c): this creature only.
fn itself_while_you_control_your_commander(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::itself(q, source, affected, so_far) && statics::you_control_your_commander_in_layers(q, source)
}

/// "... and other creatures you control get +2/+2 and have trample" (CR 613.4c, 613.1f, 702.19): the other creatures you control.
fn other_creatures_while_you_control_your_commander(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::other_creatures_you_control(q, source, affected, so_far) && statics::you_control_your_commander_in_layers(q, source)
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::PtModify,
            itself_while_you_control_your_commander,
            statics::plus_pt::<2, 2>,
            "Lieutenant \u{2014} As long as you control your commander, this creature gets +2/+2.",
        ),
        static_ability(
            Layer::PtModify,
            other_creatures_while_you_control_your_commander,
            statics::plus_pt::<2, 2>,
            "Lieutenant \u{2014} As long as you control your commander, other creatures you control get +2/+2.",
        ),
        static_ability(
            Layer::Ability,
            other_creatures_while_you_control_your_commander,
            statics::have_trample,
            "Lieutenant \u{2014} As long as you control your commander, other creatures you control have trample.",
        ),
    ],
    ..oracle::THUNDERFOOT_BALOTH
};

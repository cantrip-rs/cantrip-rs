use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Lieutenant — As long as you control your commander, this creature gets +2/+2" (CR 613.4c, 604.1).
fn itself_while_you_control_your_commander(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::itself(q, source, affected, so_far) && statics::you_control_your_commander_in_layers(q, source)
}

/// "... and creatures you control have vigilance" (CR 613.1f), this one among them.
fn your_creatures_while_you_control_your_commander(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_creatures(q, source, affected, so_far) && statics::you_control_your_commander_in_layers(q, source)
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Ability,
            your_creatures_while_you_control_your_commander,
            statics::have_vigilance,
            "Lieutenant — As long as you control your commander, creatures you control have vigilance.",
        ),
        static_ability(
            Layer::PtModify,
            itself_while_you_control_your_commander,
            statics::plus_pt::<2, 2>,
            "Lieutenant — As long as you control your commander, this creature gets +2/+2.",
        ),
    ],
    ..oracle::ANGELIC_FIELD_MARSHAL
};

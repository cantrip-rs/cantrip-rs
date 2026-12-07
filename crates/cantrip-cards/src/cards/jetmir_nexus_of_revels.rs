use cantrip_api::*;
use cantrip_mechanics::lands::count_you_control;
use cantrip_mechanics::statics::{self, have_double_strike, have_trample, have_vigilance, plus_pt};
use cantrip_oracle as oracle;

/// "... as long as you control N or more creatures" (CR 604.1, 611.3a) as a static's `affects`: each creature its controller
/// controls, while that controller controls `N` or more creatures, the count read as the earlier layers make it and by control
/// (`lands::count_you_control`). The source itself is counted and affected like any other creature of its controller.
fn your_creatures_while_you_control_n_or_more_creatures<const N: i32>(
    q: &dyn LayerQuery,
    source: ObjectId,
    affected: ObjectId,
    so_far: &Chars,
) -> bool {
    statics::your_creatures(q, source, affected, so_far) && count_you_control(q, source, &|c| c.is(CardType::Creature)) >= N
}

/// Two static abilities per tier (CR 604.1): the +1/+0 in layer 7c and the keyword in layer 6, "also" meaning the tiers stack.
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::PtModify,
            your_creatures_while_you_control_n_or_more_creatures::<3>,
            plus_pt::<1, 0>,
            "Creatures you control get +1/+0 as long as you control three or more creatures.",
        ),
        static_ability(
            Layer::Ability,
            your_creatures_while_you_control_n_or_more_creatures::<3>,
            have_vigilance,
            "Creatures you control have vigilance as long as you control three or more creatures.",
        ),
        static_ability(
            Layer::PtModify,
            your_creatures_while_you_control_n_or_more_creatures::<6>,
            plus_pt::<1, 0>,
            "Creatures you control also get +1/+0 as long as you control six or more creatures.",
        ),
        static_ability(
            Layer::Ability,
            your_creatures_while_you_control_n_or_more_creatures::<6>,
            have_trample,
            "Creatures you control also have trample as long as you control six or more creatures.",
        ),
        static_ability(
            Layer::PtModify,
            your_creatures_while_you_control_n_or_more_creatures::<9>,
            plus_pt::<1, 0>,
            "Creatures you control also get +1/+0 as long as you control nine or more creatures.",
        ),
        static_ability(
            Layer::Ability,
            your_creatures_while_you_control_n_or_more_creatures::<9>,
            have_double_strike,
            "Creatures you control also have double strike as long as you control nine or more creatures.",
        ),
    ],
    ..oracle::JETMIR_NEXUS_OF_REVELS
};

use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature can't be blocked by creatures with power 2 or less" (CR 509.1b): checked as blockers are declared, with the
    // power the blocker has then.
    keywords: Keywords::of(&[Keyword::CantBeBlockedByPowerTwoOrLess]),
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself_while_another_creature_entered_this_turn,
        statics::plus_pt::<2, 0>,
        "As long as another creature entered the battlefield under your control this turn, this creature gets +2/+0.",
    )],
    ..oracle::BRISTLEBANE_OUTRIDER
};

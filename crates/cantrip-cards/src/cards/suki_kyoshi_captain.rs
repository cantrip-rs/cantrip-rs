use cantrip_api::*;
use cantrip_mechanics::statics::{other_of_subtype_you_control, plus_pt};
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

/// "Attacking Warriors you control gain double strike until end of turn" (CR 611.2c, 612.2): the Warriors you control that are
/// attacking as the ability resolves, and none that attack later.
fn attacking_warriors_gain_double_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let warrior = g.words(item.object).subtype(Subtype::Warrior);
    effects::permanents_you_control_where_gain(g, item, &[Keyword::DoubleStrike], |g, id| g.is_attacking(id) && g.chars(id).has_subtype(warrior));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        other_of_subtype_you_control::<{ lands::sub(Subtype::Warrior) }>,
        plus_pt::<1, 1>,
        "Other Warriors you control get +1/+1.",
    )],
    abilities: &[ability(
        cost("{3}{W}"),
        attacking_warriors_gain_double_strike,
        "{3}{W}: Attacking Warriors you control gain double strike until end of turn.",
    )],
    ..oracle::SUKI_KYOSHI_CAPTAIN
};

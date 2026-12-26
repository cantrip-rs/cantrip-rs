use cantrip_api::*;
use cantrip_mechanics::{attractions, effects};
use cantrip_oracle as oracle;

/// "Visit — Creatures you control with power 2 or less gain horsemanship until end of turn." (CR 611.2c, 702.31a): the
/// creatures are those with power 2 or less as the ability resolves (CR 208.1), and each gains horsemanship until the end
/// of the turn; a creature that enters or grows later gains nothing.
fn creatures_with_power_two_or_less_gain_horsemanship(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_you_control_where_gain(g, item, &[Keyword::Horsemanship], |q, id| q.chars(id).power.is_some_and(|power| power <= 2));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[attractions::visit(
        creatures_with_power_two_or_less_gain_horsemanship,
        "Visit — Creatures you control with power 2 or less gain horsemanship until end of turn.",
    )],
    ..oracle::MERRY_GO_ROUND
};

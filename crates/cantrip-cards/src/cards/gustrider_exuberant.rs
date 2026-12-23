use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Sacrifice this creature: Creatures you control with power 5 or greater gain flying until end of turn." (CR 611.2c, 702.9)
/// The creatures with power 5 or greater as the ability resolves gain flying; a creature that reaches power 5 later gains nothing.
fn creatures_of_power_five_or_greater_gain_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_you_control_where_gain(g, item, &[Keyword::Flying], |g, id| g.chars(id).power.is_some_and(|power| power >= 5));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        creatures_of_power_five_or_greater_gain_flying,
        "Sacrifice this creature: Creatures you control with power 5 or greater gain flying until end of turn.",
    )],
    ..oracle::GUSTRIDER_EXUBERANT
};

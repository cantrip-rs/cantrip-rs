use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature you control. Then if that creature has toughness 6 or greater, transform this
/// enchantment." (CR 122.1, 608.2c, 701.27a): the toughness after the counter is on it.
fn counter_then_transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::plus_one_counter_on_target(g, item)?;
    if g.chars(creature).toughness.is_some_and(|t| t >= 6) {
        g.transform_by(item.object, item)?;
    }
    Ok(())
}

/// Gnarled Grovestrider; its vigilance is printed.
pub static BACK: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::other_creatures_you_control, statics::have_vigilance, "Other creatures you control have vigilance.")],
    ..oracle::GNARLED_GROVESTRIDER
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        counter_then_transform,
        "At the beginning of combat on your turn, put a +1/+1 counter on target creature you control. Then if that creature has toughness 6 or greater, transform this enchantment.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    back: Some(&BACK),
    ..oracle::DORMANT_GROVE
};

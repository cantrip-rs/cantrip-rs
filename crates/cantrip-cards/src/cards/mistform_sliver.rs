use cantrip_api::*;
use cantrip_mechanics::{chosen_type, lands, statics};
use cantrip_oracle as oracle;

/// "This permanent becomes the creature type of your choice in addition to its other types until end of turn." (CR 205.1b, 613.1d,
/// 611.2a): chosen as the ability resolves (CR 608.2d) by its controller, for the Sliver that has the ability.
fn becomes_a_type_of_your_choice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = chosen_type::creature_type_now(g, item.controller, item.object)?;
    g.add_effect(item.object, item.object, EffectKind::AddSubtype(chosen), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    delayed: &[ability(
        cost("{1}"),
        becomes_a_type_of_your_choice,
        "{1}: This permanent becomes the creature type of your choice in addition to its other types until end of turn.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Slivers have \"{1}: This permanent becomes the creature type of your choice in addition to its other types until end of turn.\"",
    )],
    ..oracle::MISTFORM_SLIVER
};

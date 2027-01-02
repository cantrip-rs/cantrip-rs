use cantrip_api::*;
use cantrip_mechanics::chosen_type::enters_choosing_a_creature_type;
use cantrip_oracle as oracle;

/// "The next spell of the chosen type you cast this turn can be cast as though it had flash" (CR 601.3b, 611.2c, 702.8a): a
/// permission about the player, for the type this artifact chose as it entered (CR 607.2d), wherever the artifact has gone. The first
/// spell of that type its controller casts uses it up, whether or not it needed it. With no chosen type it does nothing (the ruling).
fn the_next_spell_of_the_chosen_type_as_though_flash(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(chosen) = g.state().chosen_subtype(g.linked(item)) {
        g.add_player_effect(item.controller, item.object, EffectKind::NextSpellAsThoughFlash(SpellsNamed::WithSubtype(chosen)), Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_choosing_a_creature_type),
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(
            TAP,
            the_next_spell_of_the_chosen_type_as_though_flash,
            "{T}: The next spell of the chosen type you cast this turn can be cast as though it had flash.",
        ),
    ],
    ..oracle::PROGENITORS_ICON
};

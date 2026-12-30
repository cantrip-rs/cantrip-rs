use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Crystal deals X damage to each opponent, where X is the number of colors that spell is" (CR 120.3, 105.2): X is the spell's
/// colors as the trigger resolves, or as they last were if it has left the stack (CR 608.2h). A colorless spell deals none.
/// The trigger is the `_ABOUT_IT` form so that the spell is the trigger's subject, which `colors_of_that_spell` reads.
fn damage_each_opponent_for_each_color_of_the_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let colors = triggers::colors_of_that_spell(g, item);
    effects::damage_each_opponent(g, item, colors);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Red, Color::Green, Color::White, Color::Blue]), "{T}: Add {R}, {G}, {W}, or {U}."),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::noncreature_spell_you_cast_about_it),
            damage_each_opponent_for_each_color_of_the_spell,
            "Whenever you cast a noncreature spell, Crystal deals X damage to each opponent, where X is the number of colors that spell is.",
        ),
    ],
    ..oracle::CRYSTAL_INHUMAN_PRINCESS
};

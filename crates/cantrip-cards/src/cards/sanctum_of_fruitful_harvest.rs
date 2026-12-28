use cantrip_api::*;
use cantrip_mechanics::{choose_color_for, permanents_with_subtype_you_control, triggers};
use cantrip_oracle as oracle;

/// "Add X mana of any one color, where X is the number of Shrines you control." (CR 106.5, 608.2h): the color and the count
/// are settled as the ability resolves, this Shrine among them if it is still there, "Shrine" read through its text (CR
/// 612.2). A trigger at the beginning of a phase is no mana ability (CR 605.1b: it does not trigger from a mana ability or
/// mana being added), so it uses the stack.
fn add_x_for_each_shrine(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = choose_color_for(g, item.controller, item.object, ColorUse::AddMana)?;
    let shrine = g.words(item.object).subtype(Subtype::Shrine);
    let x = permanents_with_subtype_you_control(g, item.controller, shrine) as u32;
    g.add_mana(item.controller, color.mana(), x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_FIRST_MAIN_PHASE,
        add_x_for_each_shrine,
        "At the beginning of your first main phase, add X mana of any one color, where X is the number of Shrines you control.",
    )
    .produces_mana()],
    ..oracle::SANCTUM_OF_FRUITFUL_HARVEST
};

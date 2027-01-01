use cantrip_api::*;
use cantrip_mechanics::{choose_color_among, choose_color_for, effects};
use cantrip_oracle as oracle;

/// "Add two mana of any one color and two mana of any other color. Spend this mana only to cast creature or enchantment spells."
/// (CR 105.1, 106.4, 106.6, 608.2d): both colors are chosen as the spell resolves, the second among the four the first leaves.
fn two_of_one_color_and_two_of_another(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let first = choose_color_for(g, item.controller, item.object, ColorUse::AddMana)?;
    let others = ColorSet(0b11111 & !ColorSet::of(first).0);
    let second = choose_color_among(g, item.controller, item.object, others, ColorUse::AddMana)?;
    for color in [first, second] {
        g.add_restricted_mana(item.controller, color.mana(), 2, ManaRestriction::CREATURE_OR_ENCHANTMENT_SPELLS);
    }
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(
        two_of_one_color_and_two_of_another,
        "Add two mana of any one color and two mana of any other color. Spend this mana only to cast creature or enchantment spells.",
    ),
    mode(effects::creatures_you_control_get::<1, 0>, "Creatures you control get +1/+0 until end of turn."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::OPEN_THE_OMENPATHS };

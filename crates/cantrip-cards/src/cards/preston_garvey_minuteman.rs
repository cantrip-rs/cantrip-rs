use cantrip_api::*;
use cantrip_mechanics::{mana, targets, triggers};
use cantrip_oracle as oracle;

/// The green Aura enchantment token named Settlement (CR 111.4), with enchant land and the mana ability it gives.
pub static SETTLEMENT: CardDef = CardDef {
    name: "Settlement",
    has_cost: false,
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Enchantment]),
    subtypes: SubtypeSet::of(&[Subtype::Aura]),
    enchant: Some(targets::LAND),
    statics: &[mana::ENCHANTED_LAND_HAS_TAP_ADD_ANY_COLOR_ONE],
    delayed: &[mana::TAP_ADD_ANY_COLOR_ONE],
    text: "Enchant land\nEnchanted land has \"{T}: Add one mana of any color.\"",
    ..CardDef::BLANK
};

/// "Create a green Aura enchantment token named Settlement attached to up to one target land you control." (CR 303.4i): it isn't created
/// without a target, nor for a land it can't enchant (the rulings).
fn create_a_settlement(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let settlement = g.card_id(&SETTLEMENT);
    g.create_token_attached(settlement, item.controller, Target::Object(land))?;
    Ok(())
}

/// "Untap each enchanted permanent you control." (CR 701.26b, 303.4b): one with an Aura attached to it, whoever controls the Aura.
fn untap_your_enchanted_permanents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let enchanted: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| targets::is_enchanted(g, id)).collect();
    g.untap_together(&enchanted);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            create_a_settlement,
            "At the beginning of combat on your turn, create a green Aura enchantment token named Settlement attached to up to one target land you control. It has enchant land and \"Enchanted land has '{T}: Add one mana of any color.'\"",
        )
        .targets(&[targets::LAND_YOU_CONTROL.between(0, 1)]),
        triggered(triggers::THIS_ATTACKS, untap_your_enchanted_permanents, "Whenever Preston Garvey attacks, untap each enchanted permanent you control."),
    ],
    ..oracle::PRESTON_GARVEY_MINUTEMAN
};

pub static EXTRA: &[&CardDef] = &[&SETTLEMENT];

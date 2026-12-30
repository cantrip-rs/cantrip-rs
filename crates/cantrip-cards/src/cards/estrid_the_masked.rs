use cantrip_api::*;
use cantrip_mechanics::{targets, umbra_armor};
use cantrip_oracle as oracle;

/// "+2: Untap each enchanted permanent you control." (CR 701.26b, 303.4b): one with an Aura attached to it, whoever controls the Aura.
fn untap_your_enchanted_permanents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let enchanted: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| targets::is_enchanted(g, id)).collect();
    g.untap_together(&enchanted);
    Ok(())
}

/// The white Aura enchantment token named Mask (CR 111.4), with enchant permanent and umbra armor.
pub static MASK: CardDef = CardDef {
    name: "Mask",
    has_cost: false,
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Enchantment]),
    subtypes: SubtypeSet::of(&[Subtype::Aura]),
    enchant: Some(targets::PERMANENT),
    replacements: &[umbra_armor::UMBRA_ARMOR],
    text: "Enchant permanent\nUmbra armor",
    ..CardDef::BLANK
};

/// "Create a white Aura enchantment token named Mask attached to another target permanent." (CR 303.4i): it isn't created if it could
/// not enchant that permanent.
fn create_a_mask(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let mask = g.card_id(&MASK);
    g.create_token_attached(mask, item.controller, Target::Object(permanent))?;
    Ok(())
}

/// "−7: Mill seven cards. Return all non-Aura enchantment cards from your graveyard to the battlefield, then do the same for Aura
/// cards." (CR 701.17a, 303.4f-g): whatever put them there. The Auras come second, together, so that they can enchant what came
/// first; one that can enchant nothing stays in the graveyard.
fn mill_and_return_enchantments(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.mill(you, 7);
    for auras in [false, true] {
        g.end_sentence();
        let cards: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
        let returned: Vec<(ObjectId, PlayerId)> = cards
            .into_iter()
            .filter(|&card| {
                let chars = g.chars(card);
                chars.is(CardType::Enchantment) && chars.has_subtype(Subtype::Aura) == auras
            })
            .map(|card| (card, you))
            .collect();
        g.put_all_onto_battlefield(&returned)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), untap_your_enchanted_permanents, "+2: Untap each enchanted permanent you control."),
        ability(
            loyalty(-1),
            create_a_mask,
            "\u{2212}1: Create a white Aura enchantment token named Mask attached to another target permanent. The token has enchant permanent and umbra armor.",
        )
        .targets(&[targets::OTHER_PERMANENT]),
        ability(
            loyalty(-7),
            mill_and_return_enchantments,
            "\u{2212}7: Mill seven cards. Return all non-Aura enchantment cards from your graveyard to the battlefield, then do the same for Aura cards.",
        ),
    ],
    ..oracle::ESTRID_THE_MASKED
};

pub static EXTRA: &[&CardDef] = &[&MASK];

use cantrip_api::*;
use cantrip_mechanics::{replacements, targets, triggers};
use cantrip_oracle as oracle;

/// "Create a ... token named Selenia's Curse attached to target opponent" (CR 111.1, 303.4i): it is not created if it could not
/// enchant that player.
fn create_selenias_curse(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let curse = g.card_id(&SELENIAS_CURSE);
    g.create_token_attached(curse, item.controller, Target::Player(opponent))?;
    Ok(())
}

/// "If enchanted player would lose life" (CR 614.1a): whatever causes the loss - an effect, damage (CR 120.3a) or a payment of life
/// (CR 119.4).
fn enchanted_player_would_lose_life(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::LifeChange(l) if l.amount < 0 && q.obj(asker.source).attached_player == Some(l.player))
}

pub static SELENIAS_CURSE: CardDef = CardDef {
    name: "Selenia's Curse",
    has_cost: false,
    colors: Some(ColorSet::of(Color::Black)),
    supertypes: Supertypes { basic: false, legendary: true, snow: false, world: false },
    types: TypeSet::of(&[CardType::Enchantment]),
    subtypes: SubtypeSet::of(&[Subtype::Aura, Subtype::Curse]),
    enchant: Some(targets::PLAYER),
    replacements: &[replacement(
        ReplacementKind::LifeChange,
        enchanted_player_would_lose_life,
        replacements::twice_that_much_life,
        "you lose twice that much life",
    )],
    text: "Enchant player\nIf enchanted player would lose life, they lose twice that much life instead.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    replacements: &[replacements::GAIN_TWICE_THAT_MUCH_LIFE],
    abilities: &[triggered(
        triggers::THIS_DIES,
        create_selenias_curse,
        "When Selenia dies, create a legendary black Aura Curse enchantment token named Selenia's Curse attached to target opponent. The token has enchant player and \"If enchanted player would lose life, they lose twice that much life instead.\"",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::SELENIA_THE_CURSED_HEART
};

pub static EXTRA: &[&CardDef] = &[&SELENIAS_CURSE];

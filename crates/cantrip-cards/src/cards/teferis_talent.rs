use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "You get an emblem with 'You may activate loyalty abilities of planeswalkers you control on any player's turn any time you
/// could cast an instant.'" (CR 114.1, 606.3): the planeswalker's controller gets it; each planeswalker still activates only
/// one loyalty ability a turn (ruling 2023-04-14).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(emblem) = tokens::create_emblem(g, item.controller, &EMBLEM) {
        g.add_effect(emblem, emblem, EffectKind::InstantLoyalty(None), Duration::Indefinite);
    }
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Teferi's Talent emblem",
    has_cost: false,
    text: "You may activate loyalty abilities of planeswalkers you control on any player's turn any time you could cast an instant.",
    ..CardDef::BLANK
};

/// "Put a loyalty counter on enchanted planeswalker." (CR 122.1, 608.2h): the one this Aura is on, or was on as it left; a
/// planeswalker that has left gets nothing (CR 400.7).
fn loyalty_counter_on_enchanted(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(planeswalker) = g.last_attached_to(item.object)
        && targets::permanent(g, planeswalker)
    {
        g.add_counters(planeswalker, CounterKind::Loyalty, 1);
    }
    Ok(())
}

/// "Enchant planeswalker" (CR 702.5a). The granted ability is `delayed`'s only one (CR 613.1f).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PLANESWALKER),
    delayed: &[ability(
        loyalty(-12),
        emblem,
        "\u{2212}12: You get an emblem with \"You may activate loyalty abilities of planeswalkers you control on any player's turn any time you could cast an instant.\"",
    )],
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted planeswalker has \"\u{2212}12: You get an emblem with 'You may activate loyalty abilities of planeswalkers you control on any player's turn any time you could cast an instant.'\"",
    )],
    abilities: &[triggered(triggers::YOU_DRAW_A_CARD, loyalty_counter_on_enchanted, "Whenever you draw a card, put a loyalty counter on enchanted planeswalker.")],
    ..oracle::TEFERIS_TALENT
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];

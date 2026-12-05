use cantrip_api::*;
use cantrip_mechanics::{compleated::COMPLEATED, effects, targets, tokens};
use cantrip_oracle as oracle;

/// "0: You draw a card and lose 1 life. Proliferate." (CR 121.1, 119.3, 701.34a): the draw and the life first, then the
/// controller chooses any number of permanents and players with a counter.
fn draw_lose_proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw_a_card_and_lose_1_life(g, item)?;
    g.proliferate(item.controller, item.object)
}

/// "−2: Target creature becomes a Treasure artifact with '{T}, Sacrifice this artifact: Add one mana of any color' and loses all
/// other card types and abilities." (CR 205.1a, 611.2a, 613.1d, 613.1f, 613.6): one instruction, so one effect, for as long as
/// the permanent stays on the battlefield (no duration given). Artifact is its only card type, so its creature types go with its
/// creature type, and Treasure its only artifact type; its supertypes stay (the rulings). In layer 6 it loses its
/// abilities before the mana ability, its later part, comes.
fn become_a_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let card = g.card_id(&CARD);
    let forever = Duration::Indefinite;
    instruction(g, |g| {
        g.add_effect(item.object, creature, EffectKind::SetTypes(TypeSet::of(&[CardType::Artifact])), forever);
        g.add_effect(item.object, creature, EffectKind::LoseSubtypesOf(CardType::Artifact), forever);
        g.add_effect(item.object, creature, EffectKind::AddSubtype(Subtype::Treasure), forever);
        g.add_effect(item.object, creature, EffectKind::LoseAllAbilities, forever);
        g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(card, 0)), forever);
    });
    Ok(())
}

/// "−9: If target player has fewer than nine poison counters, they get a number of poison counters equal to the difference."
/// (CR 122.1f): the difference is worked out as it resolves; how many they then get is the core's to change (Melira's "can't
/// get poison counters", a replacement, the rulings).
fn poison_up_to_nine(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let poison = g.state().player(player).poison();
    if poison < 9 {
        g.give_poison(player, 9 - poison);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(0), draw_lose_proliferate, "0: You draw a card and lose 1 life. Proliferate."),
        ability(
            loyalty(-2),
            become_a_treasure,
            "\u{2212}2: Target creature becomes a Treasure artifact with \"{T}, Sacrifice this artifact: Add one mana of any color\" and loses all other card types and abilities.",
        )
        .targets(&[targets::CREATURE]),
        ability(
            loyalty(-9),
            poison_up_to_nine,
            "\u{2212}9: If target player has fewer than nine poison counters, they get a number of poison counters equal to the difference.",
        )
        .targets(&[targets::PLAYER]),
    ],
    replacements: &[COMPLEATED],
    delayed: tokens::TREASURE.abilities,
    ..oracle::VRASKA_BETRAYALS_STING
};

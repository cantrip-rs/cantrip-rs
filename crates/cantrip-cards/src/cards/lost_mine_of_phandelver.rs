use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};

// The Lost Mine of Phandelver dungeon (CR 309): seven rooms, the arrows between them, and each room's ability, which triggers as
// a venture marker moves into it (CR 309.4c). `Game::venture_into_the_dungeon` offers it and walks the marker (CR 701.49).

/// Room 5, Fungi Cavern (CR 611.2a, 611.2b): "your next turn" is the next one of the ability's controller.
fn fungi_cavern(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        g.add_effect(item.object, creature, EffectKind::Pump(-4, 0), Duration::UntilNextTurnOf(item.controller));
    }
    Ok(())
}

/// "Scry N" (CR 701.22a).
fn scry<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry(g, item, N)
}

pub static CARD: CardDef = CardDef {
    name: "Lost Mine of Phandelver",
    types: TypeSet::of(&[CardType::Dungeon]),
    has_cost: false,
    dungeon: &[&[1, 2], &[3, 4], &[4, 5], &[6], &[6], &[6], &[]],
    abilities: &[
        delayed_trigger(scry::<1>, "Scry 1."),
        delayed_trigger(tokens::create_goblins::<1>, "Create a 1/1 red Goblin creature token."),
        delayed_trigger(tokens::create_a_treasure, "Create a Treasure token."),
        delayed_trigger(effects::plus_one_counter_on_target, "Put a +1/+1 counter on target creature.").targets(&[targets::CREATURE]),
        delayed_trigger(effects::each_opponent_loses_1_life_you_gain_1, "Each opponent loses 1 life and you gain 1 life."),
        delayed_trigger(fungi_cavern, "Target creature gets -4/-0 until your next turn.").targets(&[targets::CREATURE]),
        delayed_trigger(|g, item| effects::draw(g, item, 1), "Draw a card."),
    ],
    labels: &[
        "Cave Entrance \u{2014} Scry 1.",
        "Goblin Lair \u{2014} Create a 1/1 red Goblin creature token.",
        "Mine Tunnels \u{2014} Create a Treasure token.",
        "Storeroom \u{2014} Put a +1/+1 counter on target creature.",
        "Dark Pool \u{2014} Each opponent loses 1 life and you gain 1 life.",
        "Fungi Cavern \u{2014} Target creature gets -4/-0 until your next turn.",
        "Temple of Dumathoin \u{2014} Draw a card.",
    ],
    ..CardDef::BLANK
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN, &tokens::TREASURE];

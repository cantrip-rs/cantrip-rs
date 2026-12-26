use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, history, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "When Niko Aris enters, create X Shard tokens." (CR 107.3m): the X it was cast with, 0 if it was not cast (the ruling); a triggered
/// ability's `counted` is its source's X, read as it triggered.
fn x_shards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &tokens::SHARD, item.counted as u32, false)?;
    Ok(())
}

/// "+1: Up to one target creature you control can't be blocked this turn. Whenever that creature deals damage this turn, return it to
/// its owner's hand." (CR 509.1b, 603.7): a delayed triggered ability that watches the creature for the rest of the turn, for damage
/// of any kind (the ruling).
fn plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::target_creature_cant_be_blocked_this_turn(g, item)?;
    g.end_sentence();
    g.delayed_trigger(DelayedWhen::WatchingThisTurn, item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::Object(creature));
    Ok(())
}

/// "Return it to its owner's hand": only if it is still on the battlefield (CR 400.7).
fn return_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = item.subject.object()
        && g.is_on_battlefield(creature)
    {
        g.return_to_hand(&[creature]);
    }
    Ok(())
}

/// "−1: Niko Aris deals 2 damage to target tapped creature for each card you've drawn this turn.": it is all dealt at once, one
/// damage event of twice that many (the ruling).
fn damage_for_each_card_drawn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let drawn = history::drawn_this_turn(g, item.controller) as u32;
    damage_target(g, item, 0, 2 * drawn);
    Ok(())
}

fn a_shard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &tokens::SHARD, 1, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            x_shards,
            "When Niko Aris enters, create X Shard tokens. (They're enchantments with \"{2}, Sacrifice this token: Scry 1, then draw a card.\")",
        ),
        ability(
            loyalty(1),
            plus_one,
            "+1: Up to one target creature you control can't be blocked this turn. Whenever that creature deals damage this turn, return it to its owner's hand.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL.optional()]),
        ability(loyalty(-1), damage_for_each_card_drawn, "\u{2212}1: Niko Aris deals 2 damage to target tapped creature for each card you've drawn this turn.")
            .targets(&[targets::TAPPED_CREATURE]),
        ability(loyalty(-1), a_shard, "\u{2212}1: Create a Shard token."),
    ],
    delayed: &[triggered(
        when(EventMask::DAMAGE, triggers::this_deals_damage),
        return_it,
        "Whenever that creature deals damage this turn, return it to its owner's hand.",
    )
    .once_per_batch()],
    ..oracle::NIKO_ARIS
};

pub static EXTRA: &[&CardDef] = &[&tokens::SHARD];

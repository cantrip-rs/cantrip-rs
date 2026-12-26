use cantrip_api::*;
use cantrip_mechanics::{library, targets, tokens};
use cantrip_oracle as oracle;

/// "Reveal the top card of your library and put it into your hand. Sarkhan deals damage to himself equal to that card's mana value."
/// (CR 701.20, 120.3c): a source that has left the battlefield has no permanent to deal damage to.
fn reveal_and_burn_himself(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let this = item.object;
    if let Some(value) = library::reveal_top_to_hand(g, item.controller) {
        if g.is_on_battlefield(this) {
            g.damage(this, Target::Object(this), value);
        }
    }
    Ok(())
}

/// "Target creature's controller sacrifices it, then that player creates a 5/5 red Dragon creature token with flying." (CR 701.21a,
/// 608.2c): the Dragon comes even when an effect keeps the creature from being sacrificed; with the target illegal nothing happens.
fn trade_for_a_dragon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let player = g.controller(creature);
    g.sacrifice(player, &[creature]);
    tokens::create(g, player, &tokens::DRAGON_5_5, 1)?;
    Ok(())
}

/// "Each Dragon creature you control deals damage equal to its power to target player or planeswalker." (CR 120.2, 608.2h): each is the
/// source of its own damage, all of it dealt at once; a power of 0 or less deals none (CR 107.1b, 120.8).
fn dragons_breathe(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let dragon = g.words(item.object).subtype(Subtype::Dragon);
    let hits: Vec<(ObjectId, Target, u32)> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).has_subtype(dragon))
        .map(|id| (id, item.target(0), g.chars(id).power.unwrap_or(0).max(0) as u32))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(0),
            reveal_and_burn_himself,
            "0: Reveal the top card of your library and put it into your hand. Sarkhan deals damage to himself equal to that card's mana value.",
        ),
        ability(
            loyalty(-2),
            trade_for_a_dragon,
            "\u{2212}2: Target creature's controller sacrifices it, then that player creates a 5/5 red Dragon creature token with flying.",
        )
        .targets(&[targets::CREATURE]),
        ability(
            loyalty(-4),
            dragons_breathe,
            "\u{2212}4: Each Dragon creature you control deals damage equal to its power to target player or planeswalker.",
        )
        .targets(&[targets::PLAYER_OR_PLANESWALKER]),
    ],
    ..oracle::SARKHAN_THE_MAD
};

pub static EXTRA: &[&CardDef] = &[&tokens::DRAGON_5_5];

use cantrip_api::*;
use cantrip_mechanics::{history, pump, targets::filters};
use cantrip_oracle as oracle;

/// "Once during each of your turns, you may cast an enchantment spell by paying life equal to its mana value rather than paying its
/// mana cost" (CR 118.9): the spell is an enchantment spell its controller casts on their own turn, and the once each turn is the
/// permission this ability has not yet used this turn (history).
fn once_each_of_your_turns_for_an_enchantment(q: &dyn Query, asker: &Asker, spell: ObjectId, player: PlayerId) -> bool {
    player == asker.controller
        && q.state().turn.active == player
        && q.chars(spell).is(CardType::Enchantment)
        && !history::permission_used_this_turn(q, asker)
}

/// "Another enchantment" for the cost's sacrifice: the card's "another" excludes the Demon itself, and the sacrificed permanent is one its controller controls (CR 701.21a).
fn another_enchantment(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id != asker.source && filters::enchantment(q, asker, id)
}

/// "{2}{B}, Sacrifice another enchantment: This creature gets +X/+0 until end of turn, where X is the sacrificed enchantment's mana
/// value." X is the mana value the sacrificed enchantment had as it last existed (CR 608.2h), read from the object the cost sacrificed.
fn plus_x_for_the_sacrificed_enchantments_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.cost_objects(item).first().map_or(0, |&enchantment| g.mana_value(enchantment) as i32);
    pump(g, item.object, item.object, x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{B}").and(sacrifice(1, another_enchantment)),
        plus_x_for_the_sacrificed_enchantments_mana_value,
        "{2}{B}, Sacrifice another enchantment: This creature gets +X/+0 until end of turn, where X is the sacrificed enchantment's mana value.",
    )],
    spell_alternatives: &[SpellAlternative {
        text: "Once during each of your turns, you may cast an enchantment spell by paying life equal to its mana value rather than paying its mana cost.",
        applies: once_each_of_your_turns_for_an_enchantment,
        cost: InsteadOfManaCost::LifeForManaValue,
        flash: false,
        ..SpellAlternative::PLAIN
    }],
    ..oracle::DEMON_OF_FATES_DESIGN
};

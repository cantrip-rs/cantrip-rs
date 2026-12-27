use cantrip_api::*;
use cantrip_mechanics::{choose, devoid, select, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

/// "For each opponent, choose a creature that player controls. Create a token that's a copy of one of those creatures, except ..."
/// (CR 707.2, 707.9b, 707.9d, 608.2d): no target, one creature an opponent, chosen in turn order as the ability resolves. The totals
/// are of the creatures' power and toughness as they are now (CR 608.2h), and with the types and the color are part of the
/// token's copiable values; it is an Eldrazi creature and of no other card type or subtype, its supertypes the copied creature's.
fn copy_one_of_their_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mut chosen: Vec<ObjectId> = Vec::new();
    for opponent in g.state().opponents(you).collect::<Vec<_>>() {
        let mut theirs = g.permanents_of(opponent);
        theirs.retain(|&p| g.chars(p).is(CardType::Creature));
        chosen.extend(choose::select(g, you, item.object, Purpose::Choose, theirs, select::creature_cards(select::exactly(1)))?);
    }
    let (power, toughness) = chosen.iter().map(|&c| g.chars(c)).fold((0, 0), |(p, t), c| (p + c.power.unwrap_or(0), t + c.toughness.unwrap_or(0)));
    // One creature chosen is the one copied: nothing is left to ask.
    let copied = if chosen.len() > 1 { choose::select(g, you, item.object, Purpose::CopyWhich, chosen, select::creature_cards(select::exactly(1)))? } else { chosen };
    if let Some(&creature) = copied.first() {
        let eldrazi = g.words(item.object).subtype(Subtype::Eldrazi);
        let values = g
            .copiable_values(creature)
            .typed(TypeSet::of(&[CardType::Creature]), SubtypeSet::of(&[eldrazi]))
            .colored(ColorSet::NONE)
            .sized(power, toughness);
        g.create_token_copies_of(values, you, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        CAST_THIS_SPELL,
        copy_one_of_their_creatures,
        "When you cast this spell, for each opponent, choose a creature that player controls. Create a token that's a copy of one of those creatures, except its power is equal to the total power of those creatures, its toughness is equal to the total toughness of those creatures, and it's a colorless Eldrazi creature.",
    )],
    ..oracle::BENTHIC_ANOMALY
};

use cantrip_api::*;
use cantrip_mechanics::{choose_color, triggers};
use cantrip_oracle as oracle;

/// "Choose a color. Creatures you control gain protection from the chosen color until end of turn." (CR 702.16, 611.2a): the color is
/// chosen as the spell resolves, and the creatures this player controls as that happens gain protection from it. Cycling is CR 702.29a.
fn protection_from_the_chosen_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = choose_color(g, item.controller, item.object)?;
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for id in creatures {
            g.add_effect(item.object, id, EffectKind::Protection(ColorSet::of(color)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], protection_from_the_chosen_color),
    abilities: &[triggers::cycling(mana("{W}"), "Cycling {W} ({W}, Discard this card: Draw a card.)")],
    ..oracle::AKROMAS_BLESSING
};

use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{animate, targets, Animation};
use cantrip_oracle as oracle;

/// "Target land becomes a 2/2 creature that's still a land. (This effect lasts indefinitely.)" (CR 205.1b, 611.2a): the land
/// keeps its types, subtypes and colors, gains Creature and is a 2/2, with no duration.
fn becomes_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    animate(
        g,
        item.object,
        land,
        &Animation {
            power: 2,
            toughness: 2,
            colors: None,
            types: TypeSet::NONE,
            subtypes: &[],
            all_creature_types: false,
            replaces_creature_types: false,
            keywords: Keywords::NONE,
            ability: None,
        },
        Duration::Indefinite,
    );
    Ok(())
}

/// "Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into your hand as it
/// resolves.)" (CR 702.27a): the buyback cost is paid, so BUYBACK sends the card to its owner's hand instead of the graveyard.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], becomes_a_creature),
    kicker: kicker(mana("{3}")),
    replacements: &[BUYBACK],
    ..oracle::VERDANT_TOUCH
};

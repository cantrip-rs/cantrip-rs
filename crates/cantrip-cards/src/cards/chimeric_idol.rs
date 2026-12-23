use cantrip_api::*;
use cantrip_mechanics::{animate, Animation};
use cantrip_oracle as oracle;

/// "Tap all lands you control. This artifact becomes a 3/3 Turtle artifact creature until end of turn." (CR 701.26a, 611.2a): the
/// tapping is part of the effect, not a cost (the ruling), so the lands can be tapped for mana in response. "Artifact creature" keeps
/// its card types, and Turtle replaces any creature types it had (CR 205.1b).
fn tap_your_lands_and_become_a_turtle(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Land)).collect();
    g.tap_together(&lands);
    let turtle = g.words(item.object).subtype(Subtype::Turtle);
    let animation = Animation {
        power: 3,
        toughness: 3,
        colors: None,
        types: TypeSet::of(&[CardType::Artifact]),
        subtypes: &[turtle],
        all_creature_types: false,
        replaces_creature_types: true,
        keywords: Keywords::NONE,
        ability: None,
    };
    animate(g, item.object, item.object, &animation, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{0}"),
        tap_your_lands_and_become_a_turtle,
        "{0}: Tap all lands you control. This artifact becomes a 3/3 Turtle artifact creature until end of turn.",
    )],
    ..oracle::CHIMERIC_IDOL
};

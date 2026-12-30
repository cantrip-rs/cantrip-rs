use cantrip_api::*;
use cantrip_mechanics::{animate, mana, Animation};
use cantrip_oracle as oracle;

/// "This artifact becomes a 2/2 Golem artifact creature until end of turn." (CR 205.1b, 611.2a, 613.1d): the artifact keeps its
/// card type and the Golem, a word of the text (CR 612), replaces whatever creature types it had. The text names no color, so the
/// colors stay as they are.
fn becomes_golem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let animation = Animation {
        power: 2,
        toughness: 2,
        colors: None,
        types: TypeSet::of(&[CardType::Artifact]),
        subtypes: &[words.subtype(Subtype::Golem)],
        all_creature_types: false,
        replaces_creature_types: true,
        keywords: Keywords::NONE,
        ability: None,
    };
    animate(g, item.object, item.object, &animation, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{2}"), becomes_golem, "{2}: This artifact becomes a 2/2 Golem artifact creature until end of turn."),
    ],
    ..oracle::GUARDIAN_IDOL
};

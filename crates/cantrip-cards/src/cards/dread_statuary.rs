use cantrip_api::*;
use cantrip_mechanics::{animate, Animation};
use cantrip_oracle as oracle;

/// "{4}: This land becomes a 4/2 Golem artifact creature until end of turn. It's still a land." (CR 613.1d, 613.4b).
fn becomes_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let subtype = g.words(item.object).subtype(Subtype::Golem);
    let animation = Animation {
        power: 4,
        toughness: 2,
        colors: None,
        types: TypeSet::of(&[CardType::Artifact]),
        subtypes: &[subtype],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::NONE,
        ability: None,
    };
    animate(g, item.object, item.object, &animation, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{4}"), becomes_creature, "{4}: This land becomes a 4/2 Golem artifact creature until end of turn. It's still a land."),
    ],
    ..oracle::DREAD_STATUARY
};

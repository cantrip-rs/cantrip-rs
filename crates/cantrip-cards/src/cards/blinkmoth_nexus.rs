use cantrip_api::*;
use cantrip_mechanics::{animate, effects, lands, targets, Animation};
use cantrip_oracle as oracle;

/// "{1}: This land becomes a 1/1 Blinkmoth artifact creature with flying until end of turn. It's still a land." (CR 613.1d, 613.4b).
fn becomes_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let subtype = g.words(item.object).subtype(Subtype::Blinkmoth);
    let animation = Animation {
        power: 1,
        toughness: 1,
        colors: None,
        types: TypeSet::of(&[CardType::Artifact]),
        subtypes: &[subtype],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Flying]),
        ability: None,
    };
    animate(g, item.object, item.object, &animation, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{1}"), becomes_creature, "{1}: This land becomes a 1/1 Blinkmoth artifact creature with flying until end of turn. It's still a land."),
        ability(cost("{1}").and(TAP), effects::target_creature_gets::<1, 1>, "{1}, {T}: Target Blinkmoth creature gets +1/+1 until end of turn.")
            .targets(&[target(targets::creature_of_subtype::<{ lands::sub(Subtype::Blinkmoth) }>)]),
    ],
    ..oracle::BLINKMOTH_NEXUS
};

use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{animate, Animation};
use cantrip_oracle as oracle;

/// "This land becomes a 3/4 Elemental creature until end of turn. It's still a land." (CR 613.1d, 613.4b): it names no color, so it
/// stays colorless; the creature type is added beside its Desert subtype (CR 205.3).
fn becomes_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let subtype = g.words(item.object).subtype(Subtype::Elemental);
    let animation = Animation {
        power: 3,
        toughness: 4,
        colors: None,
        types: TypeSet::NONE,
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
        ability(
            cost("{2}").and(exile_from_graveyard_of(1, filters::land)),
            becomes_creature,
            "{2}, Exile a land card from your graveyard: This land becomes a 3/4 Elemental creature until end of turn. It's still a land.",
        ),
    ],
    ..oracle::HOSTILE_DESERT
};

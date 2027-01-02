use cantrip_api::*;
use cantrip_mechanics::{animate, effects, lands, targets, Animation};
use cantrip_oracle as oracle;

/// "{2}: This land becomes a 2/2 Assembly-Worker artifact creature until end of turn. It's still a land." (CR 611.2a, 613.4b):
/// the creature type is a word of the land's text (CR 612.2), and setting the base power and toughness overrides earlier
/// settings but not counters or pumps (the ruling).
fn land_becomes_2_2_assembly_worker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let subtype = g.words(item.object).subtype(Subtype::AssemblyWorker);
    let animation = Animation {
        power: 2,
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

/// "Target attacking Assembly-Worker" (CR 115.1, 508.1k, 205.3m): any player's, the type read through the words of this land's
/// text (CR 612.2), that is attacking.
fn attacking_assembly_worker(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_of_subtype::<{ lands::sub(Subtype::AssemblyWorker) }>(q, asker, t) && targets::attacking_creature_filter(q, asker, t)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{2}"),
            land_becomes_2_2_assembly_worker,
            "{2}: This land becomes a 2/2 Assembly-Worker artifact creature until end of turn. It's still a land.",
        ),
        ability(cost("{1}").and(TAP), effects::target_creature_gets::<2, 2>, "{1}, {T}: Target attacking Assembly-Worker gets +2/+2 until end of turn.")
            .targets(&[target(attacking_assembly_worker)]),
    ],
    ..oracle::MISHRAS_FOUNDRY
};

use cantrip_api::*;
use cantrip_mechanics::{Animation, animate, triggers};
use cantrip_oracle as oracle;

/// "Constellation — Whenever this enchantment or another enchantment you control enters, this enchantment becomes a 5/5 Demon
/// creature with flying and haste in addition to its other types until end of turn." The animation of the source itself (CR
/// 613.1d, 613.1e, 613.4b): the Demon type is added, the 5/5 set in layer 7b, flying and haste granted, its colors untouched.
fn becomes_a_5_5_demon_with_flying_and_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let animation = Animation {
        power: 5,
        toughness: 5,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &[g.words(item.object).subtype(Subtype::Demon)],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Flying, Keyword::Haste]),
        ability: None,
    };
    animate(g, item.object, item.object, &animation, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
        becomes_a_5_5_demon_with_flying_and_haste,
        "Constellation — Whenever this enchantment or another enchantment you control enters, this enchantment becomes a 5/5 Demon creature with flying and haste in addition to its other types until end of turn.",
    )],
    ..oracle::DAXOSS_TORMENT
};

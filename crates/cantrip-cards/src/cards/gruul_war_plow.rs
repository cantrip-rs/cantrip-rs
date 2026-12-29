use cantrip_api::*;
use cantrip_mechanics::{animate, statics, Animation};
use cantrip_oracle as oracle;

/// "This artifact becomes a 4/4 Juggernaut artifact creature until end of turn." (CR 205.1b, 611.2a, 612): "a [creature type]
/// artifact creature" keeps its card types, and Juggernaut, read through this ability's words, replaces any creature types it had.
fn becomes_a_juggernaut(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let juggernaut = g.words(item.object).subtype(Subtype::Juggernaut);
    let animation = Animation {
        power: 4,
        toughness: 4,
        colors: None,
        types: TypeSet::of(&[CardType::Artifact]),
        subtypes: &[juggernaut],
        all_creature_types: false,
        replaces_creature_types: true,
        keywords: Keywords::NONE,
        ability: None,
    };
    animate(g, item.object, item.object, &animation, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{R}{G}"), becomes_a_juggernaut, "{1}{R}{G}: This artifact becomes a 4/4 Juggernaut artifact creature until end of turn.")],
    statics: &[static_ability(Layer::Ability, statics::your_creatures, statics::have_trample, "Creatures you control have trample.")],
    ..oracle::GRUUL_WAR_PLOW
};

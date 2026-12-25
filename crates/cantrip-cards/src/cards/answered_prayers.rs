use cantrip_api::*;
use cantrip_mechanics::{Animation, animate, triggers::CREATURE_YOU_CONTROL_ENTERS};
use cantrip_oracle as oracle;

/// "You gain 1 life. If this enchantment isn't a creature, it becomes a 3/3 Angel creature with flying in addition to its other types
/// until end of turn" (CR 608.2c, 613.1d, 613.4b): asked as the ability resolves, after the life is gained. The text names no colour,
/// so the enchantment keeps its own.
fn gain_one_and_become_an_angel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let me = item.object;
    g.gain_life(item.controller, 1);
    if !g.chars(me).is(CardType::Creature) {
        let animation = Animation {
            power: 3,
            toughness: 3,
            colors: None,
            types: TypeSet::NONE,
            subtypes: &[g.words(me).subtype(Subtype::Angel)],
            all_creature_types: false,
            replaces_creature_types: false,
            keywords: Keywords::of(&[Keyword::Flying]),
            ability: None,
        };
        animate(g, me, me, &animation, Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CREATURE_YOU_CONTROL_ENTERS,
        gain_one_and_become_an_angel,
        "Whenever a creature you control enters, you gain 1 life. If this enchantment isn't a creature, it becomes a 3/3 Angel creature with flying in addition to its other types until end of turn.",
    )],
    ..oracle::ANSWERED_PRAYERS
};

use cantrip_api::*;
use cantrip_mechanics::{overload, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature you control becomes a blue and red Dragon with base power and toughness 4/4, loses all
/// abilities, and gains flying." Overloaded (CR 702.96a), each creature you control does so (CR 611.2c). The effects are one
/// instruction at one timestamp (CR 608.2c), with flying gained last so that it is kept after the loss of abilities (CR 613.7).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = overload::creatures_you_control(g, item);
    let words = g.words(item.object);
    let dragon = words.subtype(Subtype::Dragon);
    let colors = words.colors(ColorSet::of(Color::Blue).with(Color::Red));
    instruction(g, |g| {
        for creature in creatures {
            g.add_effect(item.object, creature, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
            g.add_effect(item.object, creature, EffectKind::SetCreatureType(dragon), Duration::EndOfTurn);
            g.add_effect(item.object, creature, EffectKind::SetColors(colors), Duration::EndOfTurn);
            g.add_effect(item.object, creature, EffectKind::SetPt(4, 4), Duration::EndOfTurn);
            g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(&[Keyword::Flying])), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], effect),
    overload: Some(mana("{3}{U}{U}{R}{R}")),
    ..oracle::DRAGONSHIFT
};

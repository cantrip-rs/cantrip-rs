use cantrip_api::*;
use cantrip_mechanics::{choose_color_among, fight, statics, targets};
use cantrip_oracle as oracle;

/// "Creature spells you cast this turn" (CR 611.2c): a rule about spells, so one cast after the ability resolved is covered too. A copy of a
/// creature spell was not cast (CR 707.10) and is not; a spell you cast stays covered whoever controls it now.
fn creature_spells_you_cast(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    q.history().cast_of(id).is_some_and(|cast| cast.player == asker.controller) && q.chars(id).is(CardType::Creature)
}

/// "+1: Add {R} or {G}. Creature spells you cast this turn can't be countered."
fn mana_and_uncounterable(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = choose_color_among(g, item.controller, item.object, ColorSet::of(Color::Red).with(Color::Green), ColorUse::AddMana)?;
    g.add_mana(item.controller, color.mana(), 1);
    g.add_lasting_rule(item, 0, Target::None, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, statics::your_creatures, statics::plus_pt::<1, 0>, "Creatures you control get +1/+0.")],
    abilities: &[
        ability(loyalty(1), mana_and_uncounterable, "+1: Add {R} or {G}. Creature spells you cast this turn can't be countered.").produces_mana(),
        ability(loyalty(-2), fight::first_target_fights_second, "\u{2212}2: Target creature you control fights target creature you don't control.")
            .targets(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL]),
    ],
    lasting_rules: &[LastingRule { text: "Creature spells you cast this turn can't be countered.", rule: LastingRuleKind::CantBeCountered, applies: creature_spells_you_cast }],
    ..oracle::DOMRI_ANARCH_OF_BOLAS
};

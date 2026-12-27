use cantrip_api::*;
use cantrip_mechanics::{effects, players::opponents_with_three_or_more_poison_counters, targets};
use cantrip_oracle as oracle;

/// "Activate only if an opponent has three or more poison counters" (CR 602.5b), "corrupted" being an ability word (CR 207.2c).
fn an_opponent_is_corrupted(q: &dyn Query, asker: &Asker) -> bool {
    !opponents_with_three_or_more_poison_counters(q, asker.controller).is_empty()
}

/// "Target 1/1 creature": power and toughness as the layers give them (CR 115.1, 608.2b).
fn one_one_creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.chars(id).is(CardType::Creature)
        && q.chars(id).power == Some(1) && q.chars(id).toughness == Some(1))
}

/// "Spend this mana only to cast Phyrexian creature spells." (CR 106.6). "Phyrexian" is a word of the card's text, read
/// through its words (CR 612).
const fn phyrexian_creature_spells(phyrexian: Subtype) -> ManaRestriction {
    ManaRestriction::Subtypes(SubtypeSpells { creature: true, ..SubtypeSpells::of(phyrexian) })
}

fn add_for_phyrexians(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let phyrexian = g.words(asker.source).subtype(Subtype::Phyrexian);
    if let Some(color) = color {
        g.add_restricted_mana(asker.controller, color.mana(), 1, phyrexian_creature_spells(phyrexian));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(TAP, add_any_color(1).by(add_for_phyrexians).only_for(phyrexian_creature_spells(Subtype::Phyrexian)), "{T}: Add one mana of any color. Spend this mana only to cast Phyrexian creature spells."),
        ability(
            TAP,
            effects::target_creature_gets::<2, 1>,
            "Corrupted \u{2014} {T}: Target 1/1 creature gets +2/+1 until end of turn. Activate only if an opponent has three or more poison counters.",
        )
        .condition(an_opponent_is_corrupted)
        .targets(&[target(one_one_creature)]),
    ],
    ..oracle::THE_SEEDCORE
};

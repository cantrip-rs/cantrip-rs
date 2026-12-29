use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a creature spell with mana value 7 or greater" (CR 603.2, 601.2i, 202.3e): judged on the stack, the X chosen
/// for it counting.
fn you_cast_a_creature_spell_with_mana_value_7_or_greater(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && q.chars(*spell).is(CardType::Creature) && q.mana_value(*spell) >= 7 => {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            tokens::create_eldrazi_spawns::<2>,
            "When this enchantment enters, create two 0/1 colorless Eldrazi Spawn creature tokens with \"Sacrifice this token: Add {C}.\"",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_a_creature_spell_with_mana_value_7_or_greater),
            effects::gain_life_amount::<4>,
            "Whenever you cast a creature spell with mana value 7 or greater, you gain 4 life.",
        ),
    ],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ lands::sub(Subtype::Eldrazi) }>,
        statics::grant_delayed_ability,
        "Eldrazi you control have \"{T}: Add one mana of any color.\"",
    )],
    // The ability the Eldrazi have (CR 113.7): its own, so it waits out summoning sickness (CR 302.6).
    delayed: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color.")],
    ..oracle::PATH_OF_ANNIHILATION
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];

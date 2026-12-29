use cantrip_api::*;
use cantrip_mechanics::{choose_colors, triggers};
use cantrip_oracle as oracle;

/// "Add two mana in any combination of colors. Spend this mana only to cast creature spells or activate abilities of creature
/// sources." (CR 106.1b, 106.6): each mana carries the limit.
fn add_two_for_creatures(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    for color in choose_colors(g, asker.controller, asker.source, ColorSet(0b11111), 2)? {
        g.add_restricted_mana(asker.controller, color.mana(), 1, ManaRestriction::CREATURE_SPELLS_OR_ABILITIES);
    }
    Ok(())
}

/// "Whenever you cast a creature spell with power 5 or greater" (CR 603.2, 601.2i): its power as it is on the stack.
fn you_cast_a_creature_spell_with_power_5_or_greater(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_spell_you_cast(q, asker, event)?;
    let Event::SpellCast { spell, .. } = event else { return None };
    q.chars(*spell).power.is_some_and(|power| power >= 5).then_some(fired)
}

/// "Put a +1/+1 counter on Gwenna and untap it" (CR 122.1, 701.26b, 400.7): only the permanent that triggered.
fn counter_and_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        g.add_counters(item.object, CounterKind::PlusOne, 1);
        g.untap(item.object);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            TAP,
            add_by(add_two_for_creatures).yields_any(2).only_for(ManaRestriction::CREATURE_SPELLS_OR_ABILITIES),
            "{T}: Add two mana in any combination of colors. Spend this mana only to cast creature spells or activate abilities of creature sources.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_a_creature_spell_with_power_5_or_greater),
            counter_and_untap,
            "Whenever you cast a creature spell with power 5 or greater, put a +1/+1 counter on Gwenna and untap it.",
        ),
    ],
    ..oracle::GWENNA_EYES_OF_GAEA
};

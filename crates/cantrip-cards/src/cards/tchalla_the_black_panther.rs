use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS_OR_ATTACKS;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "create a tapped Vibranium token" (CR 111.10w, 110.5b).
fn create_a_tapped_vibranium(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &tokens::VIBRANIUM, 1, true)?;
    Ok(())
}

/// "Whenever you cast an artifact spell with mana value 4 or greater" (CR 603.2, 601.2i, 202.3): the spell is an artifact, not a
/// copy (CR 707.10), and it has mana value 4 or more on the stack. Only T'Challa prints this combination.
fn artifact_spell_with_mana_value_4_or_greater_you_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller && q.chars(*spell).is(CardType::Artifact) && q.mana_value(*spell) >= 4 =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS_OR_ATTACKS,
            create_a_tapped_vibranium,
            "Whenever T'Challa enters or attacks, create a tapped Vibranium token.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, artifact_spell_with_mana_value_4_or_greater_you_cast),
            effects::two_plus_one_counters_on_this,
            "Whenever you cast an artifact spell with mana value 4 or greater, put two +1/+1 counters on T'Challa.",
        ),
    ],
    ..oracle::TCHALLA_THE_BLACK_PANTHER
};

pub static EXTRA: &[&CardDef] = &[&tokens::VIBRANIUM];

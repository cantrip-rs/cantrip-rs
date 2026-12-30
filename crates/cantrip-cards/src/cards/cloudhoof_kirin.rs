use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("MillThatMany", "have target player mill cards equal to that spell's mana value?", "", "Mill", "Don't mill").no_default();

/// "Whenever you cast a Spirit or Arcane spell" (CR 603.2), about that spell, whose mana value the ability reads.
fn a_spirit_or_arcane_spell_you_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::spirit_or_arcane_spell_you_cast(q, me, event)?;
    let Event::SpellCast { spell, .. } = event else { return None };
    Fired::about(Target::Object(*spell))
}

/// "You may have target player mill X cards, where X is that spell's mana value" (CR 603.5, 608.2h, 701.17a): the mana value is
/// read as the ability resolves, or as the spell last was on the stack if it has left it.
fn may_have_target_player_mill_that_spells_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    let amount = g.mana_value(spell);
    g.mill(player, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, a_spirit_or_arcane_spell_you_cast),
        may_have_target_player_mill_that_spells_mana_value,
        "Whenever you cast a Spirit or Arcane spell, you may have target player mill X cards, where X is that spell's mana value.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::CLOUDHOOF_KIRIN
};

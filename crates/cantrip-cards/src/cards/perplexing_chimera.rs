use cantrip_api::*;
use cantrip_mechanics::{effects, exchange, triggers};
use cantrip_oracle as oracle;

const EXCHANGE: Question =
    Question::new("Exchange", "exchange control of this creature and that spell?", "If you do, you may choose new targets for the spell", "Exchange", "Don't");

/// "You may exchange control of this creature and that spell. If you do, you may choose new targets for the spell." Asked only while the
/// exchange can be made: the spell is on the stack, this creature on the battlefield, and two players control them. Which
/// two doesn't matter: the ability's controller chooses, and chooses the targets, even if they control neither (the rulings).
fn exchange_with_the_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let this = item.object;
    let Some(spell_by) = exchange::spell_controller(g, spell) else { return Ok(()) };
    if !is_live(g, this) || !g.is_on_battlefield(this) || g.controller(this) == spell_by {
        return Ok(());
    }
    if effects::ask_may(g, item.controller, this, Purpose::Ask(&EXCHANGE))? && exchange::spell_and_permanent(g, this, spell, this) {
        g.end_sentence();
        g.choose_new_targets(Target::Object(spell), item.controller)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell_about_it),
        exchange_with_the_spell,
        "Whenever an opponent casts a spell, you may exchange control of this creature and that spell. If you do, you may choose new targets for the spell.",
    )],
    ..oracle::PERPLEXING_CHIMERA
};

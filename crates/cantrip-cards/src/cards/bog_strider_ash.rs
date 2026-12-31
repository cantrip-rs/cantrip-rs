use cantrip_api::*;
use cantrip_oracle as oracle;

const PAY_TO_GAIN_TWO_LIFE: Question = Question::new("GainLife", "pay {cost} to gain 2 life?", "", "Pay {cost}", "Don't pay");

/// "Whenever a player casts a Goblin spell" (CR 603.2, 601.2i): any player's spell cast, judged on the spell as it stands, with the
/// Goblin subtype (CR 205.3m), the type read through this card's text (CR 612.2). A copy that is not cast does not trigger it
/// (CR 707.10).
fn a_player_casts_a_goblin_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if q.chars(*spell).has_subtype(q.words(me.source).subtype(Subtype::Goblin)) => Fired::PLAIN,
        _ => None,
    }
}

/// "You may pay {G}. If you do, you gain 2 life." (CR 118.12, 119.3): asked of the ability's controller as it resolves.
fn may_pay_g_to_gain_two_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{G}"), &PAY_TO_GAIN_TWO_LIFE)? {
        g.gain_life(item.controller, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, a_player_casts_a_goblin_spell),
        may_pay_g_to_gain_two_life,
        "Whenever a player casts a Goblin spell, you may pay {G}. If you do, you gain 2 life.",
    )],
    ..oracle::BOG_STRIDER_ASH
};

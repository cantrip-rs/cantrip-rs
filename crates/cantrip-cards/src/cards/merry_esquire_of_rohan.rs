use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

/// "As long as it's equipped" (CR 301.5a, 613.1f): only Merry, while an Equipment is attached to it.
fn itself_while_equipped(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected
        && q.state().battlefield().iter().any(|&id| q.state().obj(id).attached_to == Some(source) && q.chars(id).has_subtype(Subtype::Equipment))
}

/// "Whenever you attack with Merry and another legendary creature" (CR 508.1, 603.2): one declaration of attackers with Merry
/// among them and at least one other legendary creature its controller declared; they need not attack the same player (the
/// ruling). A creature put onto the battlefield attacking was never declared (CR 508.4).
fn you_attack_with_merry_and_another_legend(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { player, .. }
            if *player == me.controller
                && q.is_attacking(me.source)
                && q.state().attackers.iter().any(|a| a.id != me.source && q.chars(a.id).supertypes.legendary) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        itself_while_equipped,
        statics::have_first_strike,
        "Merry has first strike as long as it's equipped.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, you_attack_with_merry_and_another_legend),
        effects::draw_a_card,
        "Whenever you attack with Merry and another legendary creature, draw a card.",
    )],
    ..oracle::MERRY_ESQUIRE_OF_ROHAN
};

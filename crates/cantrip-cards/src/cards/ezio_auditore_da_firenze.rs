use cantrip_api::*;
use cantrip_mechanics::{effects, freerunning, triggers};
use cantrip_oracle as oracle;

static PAY: Question = Question::new(
    "PayToMakeThemLose",
    "pay {cost} to make that player lose the game?",
    "",
    "Pay {cost}",
    "Don't pay",
);

/// "Assassin spells you cast" (CR 118.9, 601.2b, 702.173a), judged as the spell is cast, from wherever you may cast it: the
/// Assassin read through this card's words (CR 612).
fn assassin_spells_you_cast_with_freerunning_open(q: &dyn Query, asker: &Asker, spell: ObjectId, player: PlayerId) -> bool {
    player == asker.controller
        && q.chars(spell).has_subtype(q.words(asker.source).subtype(Subtype::Assassin))
        && freerunning::assassin_or_commander_dealt_combat_damage(q, asker)
}

/// "You may pay {W}{U}{B}{R}{G} if that player has 10 or less life. When you do, ..." (CR 118.12, 603.12): the life is read as
/// this resolves, and paying triggers the reflexive ability, about that player.
fn pay_if_they_are_at_ten_or_less(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    if g.state().player(player).life > 10 {
        return Ok(());
    }
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{W}{U}{B}{R}{G}"), &PAY)? {
        let this = g.card_id(&CARD);
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, 0), Target::Player(player));
    }
    Ok(())
}

/// Menace is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    spell_alternatives: &[SpellAlternative {
        text: "Freerunning {B}{B}",
        applies: assassin_spells_you_cast_with_freerunning_open,
        cost: InsteadOfManaCost::Mana(mana("{B}{B}")),
        kind: WayKind::Freerunning,
        ..SpellAlternative::PLAIN
    }],
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        pay_if_they_are_at_ten_or_less,
        "Whenever Ezio deals combat damage to a player, you may pay {W}{U}{B}{R}{G} if that player has 10 or less life. When you do, that player loses the game.",
    )],
    // No matter their life total by now (the ruling).
    delayed: &[delayed_trigger(effects::that_player_loses_the_game, "When you do, that player loses the game.")],
    ..oracle::EZIO_AUDITORE_DA_FIRENZE
};

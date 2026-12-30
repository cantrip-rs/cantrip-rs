use cantrip_api::*;
use cantrip_mechanics::{effects, hand, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a Blood token for each player who lost life this turn" (CR 119.3, 111.10g): you count, a player who gained as much counts (the
/// ruling), and so does one who has left the game since (CR 800.4i).
fn a_blood_for_each_player_who_lost_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let lost = core::iter::once(you).chain(g.state().opponents_ever(you)).filter(|&p| g.history().life_lost(p) > 0).count();
    tokens::create(g, you, &tokens::BLOOD, lost as u32)?;
    Ok(())
}

const SACRIFICE_TWO_BLOOD: Question = Question::new(
    "SacrificeTwoBlood",
    "sacrifice two Blood tokens?",
    "If you do, you may put a Vampire card from your hand onto the battlefield tapped and attacking. It gains indestructible until end of turn.",
    "Sacrifice two Blood tokens",
    "Don't sacrifice",
)
.no_default();

/// "A Blood token" (CR 111.10g): a token that is a Blood.
fn blood_token(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.obj(id).token && q.chars(id).has_subtype(Subtype::Blood)
}

/// "You may sacrifice two Blood tokens. If you do, you may put a Vampire card from your hand onto the battlefield tapped and attacking. It
/// gains indestructible until end of turn." (CR 118.12, 508.4, 608.2c, 702.12): not asked with fewer than two. The Vampire card may be any
/// card of the type (CR 612.2), and only one that is a creature as it enters attacks.
fn may_sacrifice_two_blood_for_a_vampire(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !g.may_pay(g.item_asker(item, you), item.object, sacrifice(2, blood_token), &SACRIFICE_TWO_BLOOD)? {
        return Ok(());
    }
    g.end_sentence();
    let vampire = g.words(item.object).subtype(Subtype::Vampire);
    if let Some(entered) = hand::may_put_onto_battlefield_attacking(g, you, item.object, |g, card| g.chars(card).has_subtype(vampire))? {
        g.end_sentence();
        effects::gain_indestructible_until_end_of_turn(g, item.object, entered);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_END_STEP, a_blood_for_each_player_who_lost_life, "At the beginning of your end step, create a Blood token for each player who lost life this turn."),
        triggered(
            triggers::THIS_ATTACKS,
            may_sacrifice_two_blood_for_a_vampire,
            "Whenever Strefan attacks, you may sacrifice two Blood tokens. If you do, you may put a Vampire card from your hand onto the battlefield tapped and attacking. It gains indestructible until end of turn.",
        ),
    ],
    ..oracle::STREFAN_MAURER_PROGENITOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];

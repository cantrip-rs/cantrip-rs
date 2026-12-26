use cantrip_api::*;
use cantrip_mechanics::{effects, select, targets, tokens, triggers};
use cantrip_oracle as oracle;

const A_CLUE: select::Selection = select::Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Clue)]).called("Clue");

/// "You may sacrifice a Clue. When you do, ..." (CR 701.21a, 603.12): the reflexive ability's target is chosen once the Clue has been
/// sacrificed.
fn may_sacrifice_a_clue(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_sacrifice_when_you_do(g, item, A_CLUE)
}

/// "Target instant or sorcery card in your graveyard gains flashback {2}{R}{G} until end of turn" (CR 702.34a): for that cost rather than
/// the card's own mana cost.
fn grant_flashback_for_2rg(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.allow_play(card, item.controller, PlayGrant { instead: Some(mana("{2}{R}{G}")), expiry: Expiry::EndOfTurn, flashback: true, ..PlayGrant::CAST });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, |g, item| tokens::investigate(g, item.controller), "When The Fugitive Doctor enters, investigate."),
        triggered(
            triggers::THIS_ATTACKS,
            may_sacrifice_a_clue,
            "Whenever The Fugitive Doctor attacks, you may sacrifice a Clue. When you do, target instant or sorcery card in your graveyard gains flashback {2}{R}{G} until end of turn.",
        ),
    ],
    delayed: &[delayed_trigger(
        grant_flashback_for_2rg,
        "When you do, target instant or sorcery card in your graveyard gains flashback {2}{R}{G} until end of turn.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD])],
    ..oracle::THE_FUGITIVE_DOCTOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];

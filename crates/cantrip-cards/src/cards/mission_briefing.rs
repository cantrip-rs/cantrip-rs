use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select};
use cantrip_oracle as oracle;

/// "Surveil 2, then choose an instant or sorcery card in your graveyard. You may cast it this turn. If that spell would be put into your
/// graveyard, exile it instead." (CR 701.25, 608.2d, 601.3, 614.1a): chosen, not targeted, after the surveil, so a card it put there
/// may be; a card must be chosen if there is one. Cast for its own costs at the times its type allows (the ruling).
fn brief(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::surveil(g, item, 2)?;
    g.end_sentence();
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    let rule = select::instant_or_sorcery_cards(select::exactly(1));
    let chosen = choose::select(g, you, item.object, Purpose::Cast, graveyard, rule)?;
    g.end_sentence();
    if let Some(&card) = chosen.first() {
        g.allow_play(card, you, PlayGrant { expiry: Expiry::EndOfTurn, exile_instead: ExileInstead::Spell, ..PlayGrant::CAST });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], brief), ..oracle::MISSION_BRIEFING };

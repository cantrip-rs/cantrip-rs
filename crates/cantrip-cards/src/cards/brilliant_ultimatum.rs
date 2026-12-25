use cantrip_api::*;
use cantrip_mechanics::play_during_resolution::{self, Play};
use cantrip_mechanics::{choose, library, select, top_of_library};
use cantrip_oracle as oracle;

/// "Exile the top five cards of your library. An opponent separates those cards into two piles. You may play lands and cast spells
/// from one of those piles. If you cast a spell this way, you cast it without paying its mana cost." (CR 700.3, 608.2c-d, 608.2g,
/// 118.9): the cards are exiled face up, an opponent of your choice separates them and you choose a pile, either possibly empty.
/// Then you play its cards one after another in any order: a land only in your turn with a land play left (CR 305.2-3), a spell
/// whatever its timing. What you don't play stays exiled, as does the other pile (the rulings).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let top = top_of_library(g, you, 5);
    let exiled = g.exile_all(&top);
    let exiled = library::still_exiled(g, &exiled);
    let (pile, _) = choose::an_opponent_separates_you_choose(g, item, exiled)?;
    let terms = CastTerms { instead: Some(ManaCost::ZERO), caster: Some(you), ..CastTerms::default() };
    // A card whose cast was taken back (CR 734.1) isn't offered a second time.
    let mut tried: Vec<ObjectId> = Vec::new();
    loop {
        let mut playable: Vec<ObjectId> = Vec::new();
        for card in library::still_exiled(g, &pile) {
            if !tried.contains(&card) && !play_during_resolution::ways(g, card, you, terms).is_empty() {
                playable.push(card);
            }
        }
        if playable.is_empty() {
            return Ok(());
        }
        let chosen = choose::select(g, you, item.object, Purpose::Play, playable, select::cards(select::up_to(1)))?;
        let Some(&card) = chosen.first() else { return Ok(()) };
        tried.push(card);
        let ways = play_during_resolution::ways(g, card, you, terms);
        match play_during_resolution::choose(g, you, card, &ways)? {
            Some(Play::Land(way)) => {
                g.play_land_during_resolution_by(card, you, way)?;
            }
            Some(Play::Cast(way)) => {
                g.cast_during_resolution_as(card, CastTerms { way: Some(way), ..terms })?;
            }
            None => return Ok(()),
        }
    }
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::BRILLIANT_ULTIMATUM };

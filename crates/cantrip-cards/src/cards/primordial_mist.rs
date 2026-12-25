use cantrip_api::*;
use cantrip_mechanics::{effects, manifest, top_of_library, triggers};
use cantrip_oracle as oracle;

const MANIFEST: Question = Question::new("Manifest", "manifest the top card of your library?", "", "Manifest", "Don't manifest");

/// "You may manifest the top card of your library" (CR 701.40a, 608.2d): with an empty library, which every player can see, there is
/// nothing to ask.
fn may_manifest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !top_of_library(g, item.controller, 1).is_empty() && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&MANIFEST))? {
        manifest::controller_manifests(g, item)?;
    }
    Ok(())
}

/// "A face-down permanent you control" (CR 708.2).
fn face_down(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.obj(id).face_down
}

/// "You may play that card this turn" (CR 118.9, 601.3, 305.1): the card the permanent exiled as the cost became, every card of a
/// merged one (CR 731.3c); its costs are paid and its timing kept. A token that ceased to exist (CR 111.7) and a commander moved on to
/// the command zone (CR 903.9a) are not found, so nothing may be played.
fn you_may_play_that_card_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled: Vec<ObjectId> = g.history().ability_cost_objects(item.serial, CostPart(0)).collect();
    for permanent in exiled {
        for card in g.found_all_after_move(permanent) {
            g.allow_play(card, item.controller, PlayGrant { lands: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_END_STEP, may_manifest, "At the beginning of your end step, you may manifest the top card of your library."),
        ability(
            exile_permanents(1, face_down),
            you_may_play_that_card_this_turn,
            "Exile a face-down permanent you control face up: You may play that card this turn.",
        ),
    ],
    ..oracle::PRIMORDIAL_MIST
};

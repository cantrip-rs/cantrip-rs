use cantrip_api::*;
use cantrip_mechanics::{destroy_target, effects, fight, targets, triggers};
use cantrip_oracle as oracle;

/// "It gains trample and haste until end of turn" (CR 611.2a, 702.19, 702.10): one effect; nothing on a creature that has left.
fn gain_trample_and_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if targets::permanent(g, item.object) {
        let both = EffectKind::AddKeywords(Keywords::of(&[Keyword::Trample, Keyword::Haste]));
        g.add_effect(item.object, item.object, both, Duration::EndOfTurn);
    }
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(gain_trample_and_haste, "It gains trample and haste until end of turn."),
    mode(fight::this_fights_first_target, "It fights target creature you don't control.").targets(&[targets::CREATURE_YOU_DONT_CONTROL]),
]);

/// "Destroy up to one target artifact or enchantment. Shuffle this card into your library from your graveyard, then draw a card."
/// (CR 701.8, 701.24, 400.7): a chosen target that is illegal leaves the whole ability unresolved (CR 608.2b). The card is the
/// one discarded to activate it, moved only if it is still in the graveyard (not exiled instead, nor moved since); the library
/// is shuffled either way (CR 701.24c).
fn destroy_shuffle_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target(g, item, 0);
    g.end_sentence();
    let cards: Vec<ObjectId> =
        g.found_all_after_move(item.object).into_iter().filter(|&id| g.obj(id).zone.is(ZoneKind::Graveyard)).collect();
    if cards.is_empty() {
        g.shuffle(item.controller);
    } else {
        g.put_into_library(&cards, LibraryPlace::ShuffledIn);
    }
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        modal_triggered(
            triggers::THIS_ENTERS,
            &MODAL,
            "When Kogla and Yidaro enters, choose one \u{2014}\n\u{2022} It gains trample and haste until end of turn.\n\u{2022} It fights target creature you don't control.",
        ),
        ability(
            cost("{2}{R}{G}").and(DISCARD_THIS),
            destroy_shuffle_and_draw,
            "{2}{R}{G}, Discard this card: Destroy up to one target artifact or enchantment. Shuffle this card into your library from your graveyard, then draw a card.",
        )
        .targets(&[up_to_one(targets::ARTIFACT_OR_ENCHANTMENT.filter)])
        .from(ZoneKind::Hand),
    ],
    ..oracle::KOGLA_AND_YIDARO
};

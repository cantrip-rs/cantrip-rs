use cantrip_api::*;
use cantrip_mechanics::{effects, entwine};
use cantrip_oracle as oracle;

/// "Until end of turn, lands you control become 2/2 creatures that are still lands." (CR 613.1d, 613.4b, 611.2a): each land the
/// ability's controller controls as it resolves gets the creature type and 2/2 in the layers, and keeps its land type. Life's
/// split half does the same at 1/1.
fn lands_you_control_become_2_2_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Land)).collect();
    instruction(g, |g| {
        for land in lands {
            g.add_effect(item.object, land, EffectKind::AddTypes(TypeSet::of(&[CardType::Creature])), Duration::EndOfTurn);
            g.add_effect(item.object, land, EffectKind::SetPt(2, 2), Duration::EndOfTurn);
        }
    });
    Ok(())
}

/// Each mode is chosen on its own (CR 700.2). Neither has a target. Entwined, the untap comes first (CR 702.42b).
static MODAL: ModalDef = entwine::modal(&[
    mode(effects::untap_all_lands_you_control, "Untap all lands you control."),
    mode(
        lands_you_control_become_2_2_creatures,
        "Until end of turn, lands you control become 2/2 creatures that are still lands.",
    ),
]);

/// "Entwine {2}{G}" (CR 702.42a), on top of {4}{G}.
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{2}{G}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {2}{G} (choose both)"],
    ..oracle::RUDE_AWAKENING
};

use cantrip_api::*;
use cantrip_mechanics::{choose, effects, exile_this_then_return_it_transformed, rampage, select};
use cantrip_oracle as oracle;

/// "Untap up to three lands you control" (CR 701.26b): chosen as the ability resolves and not targeted, among the lands of the
/// ability's controller only, tapped or not, and untapped together.
fn untap_up_to_three_lands_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Land)).collect();
    let chosen = choose::select(g, item.controller, item.object, Purpose::Untap, lands, select::cards(select::up_to(3)))?;
    g.untap_together(&chosen);
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        untap_up_to_three_lands_you_control,
        "Whenever this creature becomes blocked, untap up to three lands you control.",
    )],
    ..oracle::LIKENESS_OF_THE_SEEKER
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::play_an_additional_land_this_turn, "I \u{2014} You may play an additional land this turn."),
        chapter(2, effects::gain_three_life, "II \u{2014} You gain 3 life."),
        chapter(3, exile_this_then_return_it_transformed, "III \u{2014} Exile this Saga, then return it to the battlefield transformed under your control."),
    ],
    back: Some(&BACK),
    ..oracle::AZUSAS_MANY_JOURNEYS
};

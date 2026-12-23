use cantrip_api::*;
use cantrip_mechanics::{effects, same_name, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a land an opponent controls with the same name as the exiled card enters" (CR 603.6a, 201.2, 607.2a): about the
/// land's controller, "that player".
fn opponents_land_named_as_the_exiled_card_enters(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { new, to, .. } = event else { return None };
    let player = q.controller(*new);
    let is_theirs = to.is(ZoneKind::Battlefield) && player != asker.controller && q.chars(*new).is(CardType::Land);
    if is_theirs && q.exiled_with(q.linked_to(asker)).into_iter().any(|card| same_name(q, *new, card)) {
        return Fired::about(Target::Player(player));
    }
    None
}

fn deal_two_to_that_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_that_player(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::exile_first_target_with_this, "Imprint \u{2014} When this creature enters, exile target land.").targets(&[targets::LAND]),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, opponents_land_named_as_the_exiled_card_enters),
            deal_two_to_that_player,
            "Whenever a land an opponent controls with the same name as the exiled card enters, this creature deals 2 damage to that player.",
        ),
    ],
    ..oracle::INVADER_PARASITE
};

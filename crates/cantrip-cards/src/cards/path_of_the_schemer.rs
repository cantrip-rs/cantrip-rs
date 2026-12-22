use cantrip_api::*;
use cantrip_mechanics::{choose, select, vote};
use cantrip_oracle as oracle;

/// "It's an artifact in addition to its other types": from the moment it enters (CR 614.12), for as long as it is there.
static AS_AN_ARTIFACT: EntersAs = EntersAs { adds_types: TypeSet::of(&[CardType::Artifact]), ..EntersAs::NONE };

/// "Each player mills two cards. Then you put a creature card from a graveyard onto the battlefield under your control. It's an
/// artifact in addition to its other types. Will of the Planeswalkers." The card may be in any player's graveyard, milled just
/// now or not (the ruling), and is not a target.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let everyone: Vec<PlayerId> = g.state().apnap().collect();
    let mills: Vec<(PlayerId, u32)> = everyone.iter().map(|&player| (player, 2)).collect();
    g.mill_together(&mills);
    let graveyards: Vec<ObjectId> = everyone.iter().flat_map(|&player| g.state().zone(Zone::graveyard(player)).to_vec()).collect();
    let rule = select::creature_cards(select::as_many_as_can(1));
    for card in choose::select(g, item.controller, item.object, Purpose::PutOntoBattlefield, graveyards, rule)? {
        g.put_onto_battlefield_as(card, item.controller, item, &AS_AN_ARTIFACT)?;
    }
    vote::planeswalk_or_chaos(g, item, &CARD)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), labels: &["planeswalk", "chaos"], ..oracle::PATH_OF_THE_SCHEMER };

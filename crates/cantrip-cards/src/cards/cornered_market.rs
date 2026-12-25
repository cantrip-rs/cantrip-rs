use cantrip_api::*;
use cantrip_mechanics::{library::object_names, same_name};
use cantrip_oracle as oracle;

/// "A nontoken permanent": every one on the battlefield, whoever controls it.
fn nontoken_permanents(q: &dyn Query) -> impl Iterator<Item = ObjectId> + '_ {
    q.state().battlefield().iter().copied().filter(|&id| !q.state().obj(id).token)
}

/// "Players can't cast spells with the same name as a nontoken permanent." (CR 101.2, 201.2a, 601.3): any player's spell, judged by its
/// name as it would be cast. An object with no name (a face-down spell or permanent, CR 708.2) shares one with nothing.
fn not_spells_named_as_a_permanent(q: &dyn Query, _: &Asker, _: PlayerId, spell: ObjectId) -> bool {
    !nontoken_permanents(q).any(|id| same_name(q, id, spell))
}

/// "Players can't play nonbasic lands with the same name as a nontoken permanent." (CR 101.2, 205.4a, 305.1): any player, from
/// anywhere, the land judged by the face it would be played as. A land put onto the battlefield is not played.
fn not_nonbasic_lands_named_as_a_permanent(q: &dyn Query, _: &Asker, _: PlayerId, _: ObjectId, face: CardId) -> bool {
    let land = q.card(face);
    land.supertypes.basic || !nontoken_permanents(q).any(|id| object_names(q, id).contains(&land.name))
}

pub static CARD: CardDef = CardDef {
    spell_rules: &[not_spells_named_as_a_permanent],
    land_play_rules: &[not_nonbasic_lands_named_as_a_permanent],
    ..oracle::CORNERED_MARKET
};

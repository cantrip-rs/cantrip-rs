use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy all creatures and planeswalkers. If it's your turn, scry 2." (CR 701.8a, 701.22a). Every creature and planeswalker
/// goes at once; indestructible and regeneration are the destroy's business. Whether it is the controller's turn is read as the
/// spell resolves (CR 608.2c).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = {
        let q: &dyn Query = g;
        q.state()
            .battlefield()
            .iter()
            .copied()
            .filter(|&id| q.chars(id).is(CardType::Creature) || q.chars(id).is(CardType::Planeswalker))
            .collect()
    };
    g.destroy_all(&doomed);
    effects::scry_two_if_its_your_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::FATED_RETRIBUTION
};

use cantrip_api::*;
use cantrip_mechanics::{library, vote};
use cantrip_oracle as oracle;

/// "You draw cards equal to the number of truth votes. Then choose an opponent at random. Truth or Consequences deals 3 damage
/// to that player for each consequences vote."
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let [truth, consequences] = vote::secretly_for_options::<2>(g, item, &CARD)?.map(|voters| count_u32(voters.len()));
    g.draw(item.controller, truth);
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    if let Some(opponent) = library::random_of(g, &opponents) {
        g.damage(item.object, Target::Player(opponent), 3 * consequences);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), labels: &["truth", "consequences"], ..oracle::TRUTH_OR_CONSEQUENCES };

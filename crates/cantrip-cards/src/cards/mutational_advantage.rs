use cantrip_api::*;
use cantrip_mechanics::{effects, prevention};
use cantrip_oracle as oracle;

/// "Permanents you control with counters on them gain hexproof and indestructible until end of turn. Prevent all damage that
/// would be dealt to those permanents this turn. Proliferate."
///
/// The permanents are those of any type its controller controls with a counter of any kind as the spell resolves (CR 611.2c,
/// and the ruling): one that gets a counter later this turn, proliferate's included, gains nothing, and one that loses its
/// counters keeps what it gained. Each sentence is its own instruction (CR 608.2c): the keywords (CR 702.11b, 702.12b), then
/// the prevention of damage to each of those same permanents until the turn ends (CR 615.1, 615.3; one that leaves the
/// battlefield is a new object the effect is not about, CR 400.7), then proliferate (CR 701.34a).
fn mutational_advantage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let protected: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.state().obj(id).has_counters()).collect();
    effects::permanents_you_control_where_gain(g, item, &[Keyword::Hexproof, Keyword::Indestructible], |_, id| protected.contains(&id));
    g.end_sentence();
    instruction(g, |g| {
        for &id in &protected {
            prevention::this_turn(g, item, Target::Object(id), 0, Shield::All);
        }
    });
    g.end_sentence();
    g.proliferate(item.controller, item.object)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], mutational_advantage),
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent all damage that would be dealt to those permanents this turn.")],
    ..oracle::MUTATIONAL_ADVANTAGE
};

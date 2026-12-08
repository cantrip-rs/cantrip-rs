use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Add {R} for each Goblin on the battlefield." (CR 106.4, 109.2, 205.3m): one {R} for each Goblin every player controls,
/// counted through the layers as the spell resolves - a changeling too, and a Kindred Goblin that is no creature
/// (CR 308.2) - possibly none, which adds nothing; all of it added at once to the spell's controller. "Goblin" is read
/// through its words (CR 612.2), so a text change that rewrites it changes what is counted.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let goblin = g.words(item.object).subtype(Subtype::Goblin);
    let goblins = g.state().battlefield().iter().filter(|&&id| g.chars(id).has_subtype(goblin)).count();
    g.add_mana(item.controller, Mana::R, goblins as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::BRIGHTSTONE_RITUAL };

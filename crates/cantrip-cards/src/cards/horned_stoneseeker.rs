use cantrip_api::*;
use cantrip_mechanics::{sacrifice_chosen, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature leaves the battlefield, sacrifice a Powerstone." (CR 603.6c, 701.21a): its controller chooses one
/// Powerstone they control, or takes the only one there is. With none, nothing is sacrificed. Other artifacts are not eligible.
fn sacrifice_a_powerstone(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    sacrifice_chosen(g, item.controller, item.object, 1, |c| c.has_subtype(Subtype::Powerstone)).map(drop)
}

/// "When this creature enters, create a tapped Powerstone token." (CR 603.6a, 111.10h)
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Menace]),
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            |g, item| tokens::create_tapped_powerstone(g, item.controller),
            "When this creature enters, create a tapped Powerstone token.",
        ),
        triggered(triggers::THIS_LEAVES, sacrifice_a_powerstone, "When this creature leaves the battlefield, sacrifice a Powerstone."),
    ],
    ..oracle::HORNED_STONESEEKER
};

pub static EXTRA: &[&CardDef] = &[&tokens::POWERSTONE];

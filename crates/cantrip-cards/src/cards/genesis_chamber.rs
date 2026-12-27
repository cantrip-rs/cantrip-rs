use cantrip_api::*;
use cantrip_mechanics::{source_is_untapped, tokens, triggers};
use cantrip_oracle as oracle;

/// "that creature's controller creates a 1/1 colorless Myr artifact creature token" (CR 111.1): one Myr under the entering
/// creature's controller, as the ability resolves. The creature is the trigger's subject, not the Chamber's controller.
fn its_controller_creates_a_myr(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        let controller = g.controller(creature);
        tokens::create(g, controller, &tokens::MYR, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, triggers::a_nontoken_creature_enters),
        its_controller_creates_a_myr,
        "Whenever a nontoken creature enters, if this artifact is untapped, that creature's controller creates a 1/1 colorless Myr artifact creature token.",
    )
    .condition(source_is_untapped)],
    ..oracle::GENESIS_CHAMBER
};

pub static EXTRA: &[&CardDef] = &[&tokens::MYR];

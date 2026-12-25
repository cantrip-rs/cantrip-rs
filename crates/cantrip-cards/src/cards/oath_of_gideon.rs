use cantrip_api::*;
use cantrip_mechanics::tokens::{self, KOR_ALLY_1_1_WHITE};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When Oath of Gideon enters, create two 1/1 white Kor Ally creature tokens" (CR 111.1, 603.6a): the tokens are created
/// under the enchantment's controller's control.
fn create_two_kor_allies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &KOR_ALLY_1_1_WHITE, 2)?;
    Ok(())
}

/// "Each planeswalker you control enters with an additional loyalty counter on it" (CR 614.1c, 122.6): a planeswalker
/// permanent about to enter the battlefield under this enchantment's controller (CR 614.12). The enchantment itself is not
/// a planeswalker, so it is never matched.
fn planeswalker_you_control_enters(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield)
            && z.controller == asker.controller
            && q.chars(z.object).is(CardType::Planeswalker))
}

fn add_a_loyalty_counter(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::Loyalty as usize] += 1;
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        create_two_kor_allies,
        "When Oath of Gideon enters, create two 1/1 white Kor Ally creature tokens.",
    )],
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        planeswalker_you_control_enters,
        add_a_loyalty_counter,
        "Each planeswalker you control enters with an additional loyalty counter on it",
    )],
    ..oracle::OATH_OF_GIDEON
};

pub static EXTRA: &[&CardDef] = &[&KOR_ALLY_1_1_WHITE];

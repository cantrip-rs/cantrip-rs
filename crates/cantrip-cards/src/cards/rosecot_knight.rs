use cantrip_api::*;
use cantrip_mechanics::effects::plus_one_counter_on_this;
use cantrip_mechanics::library::{self, Rest};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Look at the top six cards of your library. You may reveal an artifact or enchantment card from among them and put it into
/// your hand. Put the rest on the bottom of your library in a random order. If you didn't put a card into your hand this way,
/// put a +1/+1 counter on this creature." (CR 401.4, 701.20). Nothing taken, for any reason, puts the counter on.
fn look_for_an_artifact_or_enchantment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let taken = library::look_at_top(
        g,
        item.controller,
        item.object,
        6,
        (0, 1),
        true,
        |c| c.is(CardType::Artifact) || c.is(CardType::Enchantment),
        Rest::BottomRandom,
    )?;
    if taken.is_empty() {
        plus_one_counter_on_this(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        look_for_an_artifact_or_enchantment,
        "When this creature enters, look at the top six cards of your library. You may reveal an artifact or enchantment card from among them and put it into your hand. Put the rest on the bottom of your library in a random order. If you didn't put a card into your hand this way, put a +1/+1 counter on this creature.",
    )],
    ..oracle::ROSECOT_KNIGHT
};

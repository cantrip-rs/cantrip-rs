use cantrip_api::*;
use cantrip_oracle as oracle;

/// "If you control a God, a Demigod, or a legendary enchantment": the creature types read through the words of the Altar's text (CR 612).
fn you_control_a_god_demigod_or_legendary_enchantment(q: &dyn Query, asker: &Asker) -> bool {
    let types = [Subtype::God, Subtype::Demigod].map(|t| q.words(asker.source).subtype(t));
    q.permanents_of(asker.controller).into_iter().any(|id| {
        let chars = q.chars(id);
        types.iter().any(|&t| chars.has_subtype(t)) || (chars.supertypes.legendary && chars.is(CardType::Enchantment))
    })
}

/// "{T}: Add one mana of any color. If you control a God, a Demigod, or a legendary enchantment, you gain 1 life.": all one mana
/// ability (CR 605.1a), so the life too is gained at once (the ruling of 2020-01-24).
fn add_one_mana_and_gain_one_life(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let Some(color) = color else { return Ok(()) };
    g.add_mana(asker.controller, color.mana(), 1);
    g.end_sentence();
    if you_control_a_god_demigod_or_legendary_enchantment(g, asker) {
        g.gain_life(asker.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Your devotion to each color and each combination of colors is increased by one."
    play_rules: &[PlayRule::DevotionIncreased(1)],
    abilities: &[mana_ability(
        TAP,
        add_any_color(1).by(add_one_mana_and_gain_one_life),
        "{T}: Add one mana of any color. If you control a God, a Demigod, or a legendary enchantment, you gain 1 life.",
    )],
    ..oracle::ALTAR_OF_THE_PANTHEON
};

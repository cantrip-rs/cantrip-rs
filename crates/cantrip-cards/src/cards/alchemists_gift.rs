use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets};
use cantrip_oracle as oracle;

const KEYWORDS: [Keyword; 2] = [Keyword::Deathtouch, Keyword::Lifelink];

/// "Target creature gets +1/+1 and gains your choice of deathtouch or lifelink until end of turn." (CR 611.2a, 608.2d): the caster
/// chooses between the two as this resolves, then the pump and that keyword are one instruction (CR 613.6).
fn pump_and_gain_your_choice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    let labels = (0..KEYWORDS.len() as u8).map(|n| Label::Card(card, n)).collect();
    let chosen = choose::one_of(g, item.controller, item.object, labels)?;
    effects::target_creature_gets_and_gains(g, item, 1, 1, KEYWORDS[chosen as usize])
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], pump_and_gain_your_choice),
    labels: &["Deathtouch", "Lifelink"],
    ..oracle::ALCHEMISTS_GIFT
};

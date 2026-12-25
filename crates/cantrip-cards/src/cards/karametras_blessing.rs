use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "An enchanted creature or enchantment creature" (CR 303.4): a creature with an Aura attached to it, whoever controls the Aura - an
/// Equipment doesn't enchant - or one that is itself an enchantment.
fn enchanted_or_an_enchantment(q: &dyn Query, creature: ObjectId) -> bool {
    targets::is_enchanted(q, creature) || q.chars(creature).is(CardType::Enchantment)
}

/// "Target creature gets +2/+2 until end of turn. If it's an enchanted creature or enchantment creature, it also gains hexproof and
/// indestructible until end of turn." (CR 611.2a, 702.11b, 702.12b).
fn pump_and_protect_if_enchanted(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets_then_gains_if(g, item, (2, 2), enchanted_or_an_enchantment, &[Keyword::Hexproof, Keyword::Indestructible])
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], pump_and_protect_if_enchanted), ..oracle::KARAMETRAS_BLESSING };

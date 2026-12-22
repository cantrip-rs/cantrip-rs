use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Activated abilities of nontoken Rebels cost an additional "Sacrifice a land" to activate." (CR 118.8, 602.2b): every
/// activated ability, mana abilities included (CR 605.1a), whoever activates it, of a permanent (CR 109.2) that is not a token
/// (CR 111.1) and has the creature type the enchantment's text names Rebel (CR 205.3m), read through its words (CR 612.2). A
/// Rebel card in a graveyard or hand is no Rebel here, and a special action is no activated ability (CR 116.1). The player
/// activating it sacrifices one of their lands as the total cost is paid (CR 601.2h, 701.21a).
fn rebel_abilities_cost_a_land(q: &dyn Query, source: ObjectId, _: PlayerId, costed: Costed) -> Option<Cost> {
    let Costed::Ability(object, _, _) = costed else { return None };
    let rebel = q.words(source).subtype(Subtype::Rebel);
    (targets::permanent(q, object) && !q.obj(object).token && q.chars(object).has_subtype(rebel))
        .then(|| Cost::sacrifice(1, targets::filters::land))
}

pub static CARD: CardDef = CardDef { cost_additions: &[rebel_abilities_cost_a_land], ..oracle::BRUTAL_SUPPRESSION };

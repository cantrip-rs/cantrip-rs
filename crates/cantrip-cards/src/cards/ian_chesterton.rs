use cantrip_api::*;
use cantrip_mechanics::replicate;
use cantrip_mechanics::statics::{grant_delayed_ability, spell_you_cast};
use cantrip_oracle as oracle;

/// "Each Saga spell you cast has replicate." (CR 702.56a, 604.1): a spell that is a Saga on the stack and that Ian's controller
/// cast. A Saga an opponent casts gets nothing, nor does a Saga already on the battlefield.
fn saga_spell_you_cast(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &Chars) -> bool {
    chars.has_subtype(Subtype::Saga) && spell_you_cast(view, source, affected)
}

pub static CARD: CardDef = CardDef {
    delayed: &[replicate::granted_for_its_mana_cost(
        "The replicate cost is equal to its mana cost. (When you cast that Saga, copy it for each time you paid its replicate cost. Copies of Saga spells become tokens.)",
    )],
    statics: &[static_ability(
        Layer::Ability,
        saga_spell_you_cast,
        grant_delayed_ability,
        "Science Teacher \u{2014} Each Saga spell you cast has replicate. The replicate cost is equal to its mana cost.",
    )
    .everywhere()],
    ..oracle::IAN_CHESTERTON
};

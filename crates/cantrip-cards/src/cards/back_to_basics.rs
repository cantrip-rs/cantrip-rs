use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Nonbasic lands don't untap during their controllers' untap steps" (CR 502.3, 205.4): every land without the basic
/// supertype, whoever controls it, judged as the untap step begins. A rule of this enchantment, not an ability of the lands,
/// and only the untap step: another effect untaps them as usual.
fn nonbasic_lands_dont_untap(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    let c = q.chars(id);
    c.is(CardType::Land) && !c.supertypes.basic
}

pub static CARD: CardDef = CardDef { untap_bans: &[nonbasic_lands_dont_untap], ..oracle::BACK_TO_BASICS };

use web_ui::{ROUTE_FAMILIES, SHELL_ENTRY_HREFS};

#[test]
fn route_family_ids_are_unique() {
    let ids: Vec<_> = ROUTE_FAMILIES.iter().map(|family| family.id).collect();
    assert_eq!(ids.len(), ids.iter().collect::<std::collections::HashSet<_>>().len());
}

#[test]
fn shell_entry_hrefs_have_route_families() {
    for href in SHELL_ENTRY_HREFS {
        assert!(
            ROUTE_FAMILIES.iter().any(|family| family.href == *href),
            "shell href {href} is not in ROUTE_FAMILIES (PRODUCT_IA §4)"
        );
    }
}

pub(crate) const DCIM_RESOURCES: &[&str] = nautobot::dcim::DcimApi::RESOURCE_PATHS;
pub(crate) const IPAM_RESOURCES: &[&str] = nautobot::ipam::IpamApi::RESOURCE_PATHS;
pub(crate) const CIRCUITS_RESOURCES: &[&str] = nautobot::circuits::CircuitsApi::RESOURCE_PATHS;
pub(crate) const CLOUD_RESOURCES: &[&str] = nautobot::cloud::CloudApi::RESOURCE_PATHS;
pub(crate) const TENANCY_RESOURCES: &[&str] = nautobot::tenancy::TenancyApi::RESOURCE_PATHS;
pub(crate) const EXTRAS_RESOURCES: &[&str] = nautobot::extras::ExtrasApi::RESOURCE_PATHS;
pub(crate) const USERS_RESOURCES: &[&str] = nautobot::users::UsersApi::RESOURCE_PATHS;
pub(crate) const VIRTUALIZATION_RESOURCES: &[&str] =
    nautobot::virtualization::VirtualizationApi::RESOURCE_PATHS;
pub(crate) const VPN_RESOURCES: &[&str] = nautobot::vpn::VpnApi::RESOURCE_PATHS;
pub(crate) const WIRELESS_RESOURCES: &[&str] = nautobot::wireless::WirelessApi::RESOURCE_PATHS;
pub(crate) const LOAD_BALANCERS_RESOURCES: &[&str] =
    nautobot::load_balancers::LoadBalancersApi::RESOURCE_PATHS;
pub(crate) const DATA_VALIDATION_RESOURCES: &[&str] =
    nautobot::data_validation::DataValidationApi::RESOURCE_PATHS;

pub(crate) fn print_resources(group: Option<&str>) {
    match group {
        None => {
            println!("dcim");
            list_resource_group(DCIM_RESOURCES);
            println!("ipam");
            list_resource_group(IPAM_RESOURCES);
            println!("circuits");
            list_resource_group(CIRCUITS_RESOURCES);
            println!("cloud");
            list_resource_group(CLOUD_RESOURCES);
            println!("tenancy");
            list_resource_group(TENANCY_RESOURCES);
            println!("extras");
            list_resource_group(EXTRAS_RESOURCES);
            println!("users");
            list_resource_group(USERS_RESOURCES);
            println!("virtualization");
            list_resource_group(VIRTUALIZATION_RESOURCES);
            println!("vpn");
            list_resource_group(VPN_RESOURCES);
            println!("wireless");
            list_resource_group(WIRELESS_RESOURCES);
            println!("load-balancers");
            list_resource_group(LOAD_BALANCERS_RESOURCES);
            println!("data-validation");
            list_resource_group(DATA_VALIDATION_RESOURCES);
        }
        Some("dcim") => list_resource_group(DCIM_RESOURCES),
        Some("ipam") => list_resource_group(IPAM_RESOURCES),
        Some("circuits") => list_resource_group(CIRCUITS_RESOURCES),
        Some("cloud") => list_resource_group(CLOUD_RESOURCES),
        Some("tenancy") => list_resource_group(TENANCY_RESOURCES),
        Some("extras") => list_resource_group(EXTRAS_RESOURCES),
        Some("users") => list_resource_group(USERS_RESOURCES),
        Some("virtualization") => list_resource_group(VIRTUALIZATION_RESOURCES),
        Some("vpn") => list_resource_group(VPN_RESOURCES),
        Some("wireless") => list_resource_group(WIRELESS_RESOURCES),
        Some("load-balancers") => list_resource_group(LOAD_BALANCERS_RESOURCES),
        Some("data-validation") => list_resource_group(DATA_VALIDATION_RESOURCES),
        Some(other) => {
            println!("unknown group '{}'", other);
        }
    }
}

fn list_resource_group(resources: &[&str]) {
    for path in resources {
        println!("  {}", resource_name(path));
    }
}

pub(crate) fn resource_name(path: &str) -> &str {
    let path = path.trim_end_matches('/');
    path.rsplit_once('/').map_or(path, |(_, name)| name)
}

pub(crate) fn find_resource_path(resources: &[&'static str], name: &str) -> Option<&'static str> {
    resources
        .iter()
        .copied()
        .find(|path| resource_name(path) == name)
}

pub(crate) fn resource_path_with_id(path: &str, id: &str) -> String {
    format!("{}/{}/", path.trim_end_matches('/'), id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resource_path_with_id_appends_trailing_slash() {
        let path = resource_path_with_id("dcim/devices/", "42");
        assert_eq!(path, "dcim/devices/42/");
    }

    #[test]
    fn find_resource_path_matches_known_resource() {
        let path = find_resource_path(DCIM_RESOURCES, "devices");
        assert_eq!(path, Some("dcim/devices/"));
        let missing = find_resource_path(DCIM_RESOURCES, "not-a-device");
        assert!(missing.is_none());
    }
}

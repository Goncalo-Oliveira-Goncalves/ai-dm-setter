<script lang="ts">
    import { useSidebar } from "$lib/components/ui/sidebar/index.js";
    const sidebar = useSidebar();

    import ChevronUp from "@lucide/svelte/icons/chevron-up";
    import CalendarIcon from "@lucide/svelte/icons/calendar";
    import HouseIcon from "@lucide/svelte/icons/house";
    import InboxIcon from "@lucide/svelte/icons/inbox";
    import SearchIcon from "@lucide/svelte/icons/search";
    import SettingsIcon from "@lucide/svelte/icons/settings";
    import * as Sidebar from "$lib/components/ui/sidebar/index.js";
    import * as DropdownMenu from "$lib/components/ui/dropdown-menu/index.js";
    import * as Kbd from "$lib/components/ui/kbd/index.js";
    import TeamSwitcher from "$lib/components/team-switcher.svelte";

    // Menu items.
    const items = [
        {
            title: "Script",
            url: "#",
            icon: HouseIcon,
            kbd: "ctrl+b",
            notifications: 3,
        },
        {
            title: "Messages",
            url: "#",
            icon: InboxIcon,
            kbd: "ctrl+b",
            notifications: 7,
        },
        {
            title: "Reports",
            url: "#",
            icon: CalendarIcon,
            kbd: "ctrl+b",
            notifications: 2,
        },
        {
            title: "Context",
            url: "#",
            icon: SearchIcon,
            kbd: "ctrl+b",
            notifications: 0,
        },
        {
            title: "Settings",
            url: "#",
            icon: SettingsIcon,
            kbd: "ctrl+b",
            notifications: 0,
        },
    ];

    const workspaces: { name: string; logo: null; plan: string }[] = [
        { name: "lol", logo: null, plan: "badass" },
        { name: "kiss my ass", logo: null, plan: "badass" },
    ];
</script>

<Sidebar.Root>
    <Sidebar.Header>
        <TeamSwitcher teams={workspaces} />
    </Sidebar.Header>
    <Sidebar.Content>
        <Sidebar.GroupContent>
            <Sidebar.Menu class="p-2">
                {#each items as item (item.title)}
                    <Sidebar.MenuItem>
                        <Sidebar.MenuButton>
                            {#snippet child({ props })}
                                <a href={item.url} {...props}>
                                    <item.icon />
                                    <span>{item.title}</span>
                                    <Sidebar.MenuBadge>
                                        {#if item.notifications != 0}
                                            <Kbd.Root class="text-blue-500 bg-blue-100">{item.notifications}</Kbd.Root>
                                        {:else}
                                            <Kbd.Root>{item.kbd}</Kbd.Root>
                                        {/if}
                                    </Sidebar.MenuBadge>
                                </a>
                            {/snippet}
                        </Sidebar.MenuButton>
                    </Sidebar.MenuItem>
                {/each}
            </Sidebar.Menu>
        </Sidebar.GroupContent>
    </Sidebar.Content>
</Sidebar.Root>

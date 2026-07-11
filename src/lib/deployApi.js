/**
 * Deploy API — invoke wrappers for all Tauri deploy commands.
 */

import { invoke } from './invoke.js';

export async function deployStatus(host) {
  return invoke('deploy_status', { host });
}

export async function deployRun(host) {
  return invoke('deploy_run', { host });
}

export async function deployInit(host) {
  return invoke('deploy_init', { host });
}

export async function deployVerify(host) {
  return invoke('deploy_verify', { host });
}

export async function deployStop(host) {
  return invoke('deploy_stop', { host });
}

export async function deployRestart(host) {
  return invoke('deploy_restart', { host });
}

export async function deployListServers() {
  return invoke('deploy_list_servers');
}

export async function deployLambdaInstances(apiKey) {
  return invoke('deploy_lambda_instances', { apiKey });
}

export async function deployAddServer(name, host, gpu) {
  return invoke('deploy_add_server', { name, host, gpu: gpu || 'GH200' });
}

export async function deployRemoveServer(host) {
  return invoke('deploy_remove_server', { host });
}

export async function deployClearFleet(keepHosts) {
  return invoke('deploy_clear_fleet', { keepHosts });
}

export async function deploySyncFleet() {
  return invoke('deploy_sync_fleet');
}

export async function deployGetLambdaKey() {
  return invoke('deploy_get_lambda_key');
}

export async function deploySetLambdaKey(key) {
  return invoke('deploy_set_lambda_key', { key });
}
